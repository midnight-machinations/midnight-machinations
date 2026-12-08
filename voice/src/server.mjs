import http from 'node:http';
import { canForwardVoice } from './routing.mjs';
import { timingSafeEqual } from 'node:crypto';
import { createWorker } from 'mediasoup';
import { WebSocketServer, WebSocket } from 'ws';

// Never log session tokens: they are credentials. Scopes are shortened to correlate with Rust's logs.
function log(event, details = {}, level = 'log') {
  console[level](`${new Date().toISOString()} [voice] ${event} ${JSON.stringify(details)}`);
}
const warn = (event, details) => log(event, details, 'warn');
// Observes fatal errors without changing Node's default behavior of exiting.
process.on('uncaughtExceptionMonitor', (error, origin) => warn('process crashing', { origin, error: error?.stack ?? String(error) }));
process.on('exit', code => log('process exiting', { code, uptimeMs: Math.round(process.uptime() * 1000) }));

const secret = process.env.VOICE_CONTROL_SECRET;
if (!secret) throw new Error('VOICE_CONTROL_SECRET is required');
const host = process.env.VOICE_LISTEN_ADDRESS ?? '127.0.0.1';
const mediaHost = process.env.VOICE_MEDIA_ADDRESS ?? '127.0.0.1';
const announcedAddress = process.env.VOICE_ANNOUNCED_ADDRESS ?? '127.0.0.1';
const basePort = Number(process.env.VOICE_MEDIA_PORT ?? 44400);
const workers = [];
for (let index = 0; index < 3; index++) {
  const worker = await createWorker({ logLevel: 'warn' });
  worker.on('died', error => {
    warn('mediasoup worker died; exiting', { worker: index, pid: worker.pid, error: error?.message });
    process.exit(1);
  });
  const webRtcServer = await worker.createWebRtcServer({ listenInfos: [
    { protocol: 'udp', ip: mediaHost, announcedAddress, port: basePort + index },
    { protocol: 'tcp', ip: mediaHost, announcedAddress, port: basePort + index },
  ] });
  workers.push({ worker, webRtcServer });
}
const rooms = new Map();
let policies = new Map();
let control;
let lastHeartbeat = 0;
let version = 0;
let frozen = false;
let nextWorker = 0;
// All worker mutations and signaling requests share an ordered queue.
let pending = Promise.resolve();
// A slow or hung operation delays freeze acknowledgements. Rust drops everyone after two seconds without one.
const SLOW_MS = 250;
let running;
let queued = 0;
function enqueue(label, action) {
  const queuedAt = Date.now();
  queued++;
  const result = pending.then(async () => {
    const startedAt = Date.now();
    running = { label, startedAt, warnAfter: 1000 };
    try { return await action(); }
    finally {
      queued--;
      running = undefined;
      const waitMs = startedAt - queuedAt;
      const runMs = Date.now() - startedAt;
      if (waitMs + runMs >= SLOW_MS) warn('slow operation', { label, waitMs, runMs, queued });
    }
  });
  pending = result.catch(error => warn('operation failed', { label, error: error.stack }));
  return result;
}
function send(socket, data) {
  if (socket.readyState === WebSocket.OPEN) socket.send(JSON.stringify(data));
}
// Rust shares lobby voice presence with the room; game presence stays private there.
function reportPresence() {
  if (control?.readyState !== WebSocket.OPEN) return;
  const presence = {};
  for (const [scope, room] of rooms) presence[scope] = [...room.peers.keys()];
  send(control, { presence });
}
function healthy() { return control?.readyState === WebSocket.OPEN && Date.now() - lastHeartbeat < 3500; }
function allowed(listener, speaker) {
  if (frozen || !healthy() || listener.closed || speaker.closed || listener === speaker) return false;
  const from = policies.get(speaker.token);
  const to = policies.get(listener.token);
  return canForwardVoice(from, to, listener.deafened);
}
function peerCount() { return [...rooms.values()].reduce((sum, room) => sum + room.peers.size, 0); }
function describePeer(peer) { return peer ? { peer: peer.id, scope: peer.scope.slice(0, 8) } : {}; }
function closePeer(peer, reason) {
  if (peer.closed) return;
  peer.closed = true;
  log('peer closed', { ...describePeer(peer), reason, ageMs: Date.now() - peer.joinedAt });
  if (peer.room.peers.get(peer.id) === peer) peer.room.peers.delete(peer.id);
  for (const other of peer.room.peers.values()) {
    const entry = other.consumers.get(peer.id);
    if (entry) {
      entry.consumer.close();
      other.consumers.delete(peer.id);
      send(other.socket, { type: 'consumerClosed', id: entry.consumer.id });
    }
  }
  for (const transport of peer.transports.values()) transport.close();
  // The browser logs this reason, so it must not reveal game state.
  peer.socket.close(1000, reason);
  reportPresence();
}
function failClosed(reason) {
  warn('DROPPING ALL PEERS', { reason, rooms: rooms.size, peers: peerCount(),
    sinceHeartbeatMs: lastHeartbeat ? Date.now() - lastHeartbeat : null, version, frozen, queued,
    running: running && { label: running.label, runMs: Date.now() - running.startedAt } });
  policies = new Map();
  for (const room of rooms.values()) {
    // Closing the router stops forwarding without waiting for browser cooperation.
    room.router.close();
    for (const peer of [...room.peers.values()]) closePeer(peer, `All peers dropped: ${reason}`);
  }
  rooms.clear();
}
async function reconcile(room) {
  // Revoke all obsolete routes before granting any new ones.
  const pauses = [];
  const resumes = [];
  for (const listener of room.peers.values()) {
    for (const [speakerId, entry] of listener.consumers) {
      const speaker = room.peers.get(speakerId);
      if (!entry.ready || !speaker || !allowed(listener, speaker)) {
        if (!entry.consumer.paused) pauses.push(entry.consumer.pause());
      } else if (entry.consumer.paused) resumes.push(entry.consumer);
    }
  }
  await Promise.all(pauses);
  await Promise.all(resumes.filter(consumer => !consumer.closed && healthy()).map(consumer => consumer.resume()));
}
async function addConsumers(room) {
  for (const listener of room.peers.values()) {
    if (!listener.recv || !listener.capabilities) continue;
    for (const speaker of room.peers.values()) {
      if (speaker === listener || !speaker.producer || listener.consumers.has(speaker.id)) continue;
      if (!room.router.canConsume({ producerId: speaker.producer.id, rtpCapabilities: listener.capabilities })) continue;
      const consumer = await listener.recv.consume({ producerId: speaker.producer.id,
        rtpCapabilities: listener.capabilities, paused: true });
      listener.consumers.set(speaker.id, { consumer, ready: false });
      // No group, mute, permission, or producer-paused metadata goes to listeners.
      send(listener.socket, { type: 'consumer', id: consumer.id, producerId: speaker.producer.id,
        kind: consumer.kind, rtpParameters: consumer.rtpParameters, sourceId: speaker.id });
    }
  }
}
async function applyPolicy(message) {
  if (!Number.isSafeInteger(message.version) || message.version <= version || !Array.isArray(message.rooms)) return;
  version = message.version;
  const next = new Map();
  for (const room of message.rooms) for (const member of room.members) {
    next.set(member.token, { ...member, scope: room.scope });
  }
  policies = next;
  frozen = false;
  for (const [scope, room] of rooms) {
    for (const peer of [...room.peers.values()]) {
      const policy = policies.get(peer.token);
      if (!policy || policy.scope !== scope || policy.id !== peer.id) closePeer(peer, 'Session no longer authorized');
    }
    await reconcile(room);
    if (![...policies.values()].some(policy => policy.scope === scope)) {
      room.router.close();
      rooms.delete(scope);
    }
  }
}
async function getRoom(scope) {
  if (rooms.has(scope)) return rooms.get(scope);
  const worker = workers[nextWorker++ % workers.length];
  const router = await worker.worker.createRouter({ mediaCodecs: [
    { kind: 'audio', mimeType: 'audio/opus', clockRate: 48000, channels: 2 },
  ] });
  const room = { router, webRtcServer: worker.webRtcServer, peers: new Map() };
  rooms.set(scope, room);
  return room;
}
function groupSet(value) {
  if (!Array.isArray(value) || value.length > 16 || value.some(group => typeof group !== 'string' || group.length > 32)) {
    throw new Error('Invalid group settings');
  }
  return new Set(value);
}
async function handle(socket, state, request) {
  if (!healthy()) throw new Error('Voice unavailable');
  if (request.action === 'join') {
    if (state.peer || typeof request.token !== 'string') throw new Error('Invalid session');
    const policy = policies.get(request.token);
    if (!policy) throw new Error('Invalid session');
    const room = await getRoom(policy.scope);
    const previous = room.peers.get(policy.id);
    if (previous) closePeer(previous, 'Replaced by a newer connection');
    const peer = { id: policy.id, token: request.token, scope: policy.scope, joinedAt: Date.now(), socket, room, closed: false,
      deafened: groupSet(request.deafened ?? []),
      transports: new Map(), consumers: new Map() };
    state.peer = peer;
    room.peers.set(peer.id, peer);
    log('peer joined', { ...describePeer(peer), roomPeers: room.peers.size });
    reportPresence();
    return { routerRtpCapabilities: room.router.rtpCapabilities, iceServers: JSON.parse(process.env.VOICE_ICE_SERVERS ?? '[]') };
  }
  const peer = state.peer;
  if (!peer || peer.closed || !policies.has(peer.token)) throw new Error('Invalid session');
  const room = peer.room;
  switch (request.action) {
    case 'preferences':
      peer.deafened = groupSet(request.deafened);
      await reconcile(room);
      return {};
    case 'createTransport': {
      if (!['send', 'recv'].includes(request.direction) || peer[request.direction]) throw new Error('Invalid transport');
      const transport = await room.router.createWebRtcTransport({ webRtcServer: room.webRtcServer,
        enableUdp: true, enableTcp: true, preferUdp: true, initialAvailableOutgoingBitrate: 600000 });
      peer.transports.set(transport.id, transport);
      peer[request.direction] = transport;
      const transportState = (kind, value) => log(`transport ${kind} state`, { ...describePeer(peer), direction: request.direction, value });
      transport.on('icestatechange', value => transportState('ICE', value));
      transport.on('dtlsstatechange', value => {
        transportState('DTLS', value);
        if (value === 'closed') socket.close(1000, 'DTLS closed');
      });
      return { id: transport.id, iceParameters: transport.iceParameters,
        iceCandidates: transport.iceCandidates, dtlsParameters: transport.dtlsParameters };
    }
    case 'connectTransport': {
      const transport = peer.transports.get(request.transportId);
      if (!transport) throw new Error('Invalid transport');
      await transport.connect({ dtlsParameters: request.dtlsParameters });
      return {};
    }
    case 'produce': {
      if (!peer.send || peer.producer || request.kind !== 'audio') throw new Error('Invalid producer');
      // Keep one stable producer even while game permissions forbid speaking.
      // Only private, server-owned consumers determine where its audio can go.
      peer.producer = await peer.send.produce({ kind: 'audio', rtpParameters: request.rtpParameters });
      await addConsumers(room);
      return { id: peer.producer.id };
    }
    case 'receive':
      peer.capabilities = request.rtpCapabilities;
      await addConsumers(room);
      return {};
    case 'consumerReady': {
      const entry = [...peer.consumers.values()].find(entry => entry.consumer.id === request.consumerId);
      if (!entry) throw new Error('Invalid consumer');
      entry.ready = true;
      await reconcile(room);
      return {};
    }
    default: throw new Error('Unknown request');
  }
}
const publicServer = http.createServer((_, response) => {
  response.writeHead(200, { 'content-type': 'text/plain' });
  response.end(healthy() ? 'voice ready\n' : 'waiting for game server\n');
});
const publicSockets = new WebSocketServer({ server: publicServer, maxPayload: 65536 });
publicSockets.on('connection', (socket, request) => {
  const origins = process.env.VOICE_ALLOWED_ORIGINS?.split(',');
  if (origins && !origins.includes(request.headers.origin)) {
    warn('signaling rejected', { reason: 'origin not allowed', origin: request.headers.origin });
    socket.close(1008);
    return;
  }
  const state = {};
  const reject = reason => {
    // Messages already in flight can arrive after the first rejection.
    if (socket.readyState === WebSocket.OPEN) warn('signaling rejected', { ...describePeer(state.peer), reason, requests, outstanding });
    socket.close(1008, reason);
  };
  let outstanding = 0;
  let windowStart = Date.now();
  let requests = 0;
  const authTimeout = setTimeout(() => { if (!state.peer) reject('Join timeout'); }, 10000);
  socket.on('message', raw => {
    if (Date.now() - windowStart >= 1000) { windowStart = Date.now(); requests = 0; }
    // A room can initialize 30 consumers at once; bound abuse without blocking that burst.
    if (++requests > 150 || ++outstanding > 150) { reject('Rate limited'); return; }
    let message;
    try { message = JSON.parse(raw.toString()); } catch { reject('Invalid JSON'); return; }
    // JSON.parse accepts 'null', and reading a property of null here would crash the service.
    if (!Number.isSafeInteger(message?.id)) { reject('Invalid request'); return; }
    const action = String(message.action).slice(0, 32);
    // Browsers ping to keep proxies (Cloudflare) from closing an idle socket. Answer outside the
    // queue and health check so slow work or a control hiccup can't turn a ping into a disconnect.
    if (action === 'ping') { outstanding--; send(socket, { id: message.id, data: {} }); return; }
    enqueue(`request ${action}`, async () => {
      if (socket.readyState !== WebSocket.OPEN) return;
      try { send(socket, { id: message.id, data: await handle(socket, state, message) }); }
      catch (error) {
        warn('request failed', { ...describePeer(state.peer), action, error: error.message });
        send(socket, { id: message.id, error: 'Voice request failed. Reconnect to retry.' });
      }
    }).finally(() => { outstanding--; });
  });
  socket.on('close', (code, reason) => {
    clearTimeout(authTimeout);
    log('signaling closed', { ...describePeer(state.peer), code, reason: reason.toString() });
    enqueue('peer disconnect', () => { if (state.peer) closePeer(state.peer, 'Signaling closed'); });
  });
  socket.on('error', error => {
    warn('signaling error', { ...describePeer(state.peer), error: error.message });
    socket.close();
  });
});
const controlServer = http.createServer();
const controlSockets = new WebSocketServer({ server: controlServer, path: '/control', maxPayload: 2 * 1024 * 1024,
  verifyClient: ({ req }, done) => {
    const supplied = Buffer.from(req.headers.authorization ?? '');
    const expected = Buffer.from(`Bearer ${secret}`);
    const authorized = supplied.length === expected.length && timingSafeEqual(supplied, expected);
    if (!authorized) warn('control rejected', { reason: 'wrong secret' });
    done(authorized, 401);
  },
});
controlSockets.on('connection', socket => {
  // There is one game-server authority. Never merge policies from two authorities.
  if (control?.readyState === WebSocket.OPEN) {
    warn('control rejected', { reason: 'another control connection is open', sinceHeartbeatMs: lastHeartbeat ? Date.now() - lastHeartbeat : null });
    socket.close(1008);
    return;
  }
  const connectedAt = Date.now();
  log('control connected');
  failClosed('New control connection');
  control = socket;
  version = 0;
  lastHeartbeat = 0;
  socket.on('message', raw => {
    let message;
    try { message = JSON.parse(raw.toString()); } catch { warn('control sent invalid JSON'); socket.close(1008); return; }
    if (socket !== control) return;
    if (lastHeartbeat && Date.now() - lastHeartbeat >= 2000) warn('late control heartbeat', { gapMs: Date.now() - lastHeartbeat });
    lastHeartbeat = Date.now();
    enqueue(Number.isSafeInteger(message?.freeze) ? 'control freeze' : 'control policy', async () => {
      if (socket !== control) return;
      if (Number.isSafeInteger(message.freeze)) {
        frozen = true;
        await Promise.all([...rooms.values()].map(reconcile));
        send(socket, { frozen: message.freeze });
      } else await applyPolicy(message);
    }).catch(error => {
      warn('closing control after a failed operation', { error: error.message });
      socket.close();
    });
  });
  socket.on('close', (code, reason) => {
    warn('control closed', { code, reason: reason.toString(), ageMs: Date.now() - connectedAt, current: control === socket });
    if (control === socket) { control = undefined; failClosed('Control connection closed'); }
  });
  socket.on('error', error => {
    warn('control error', { error: error.message });
    socket.close();
  });
});
let lastCheck = Date.now();
setInterval(() => {
  const now = Date.now();
  // A blocked event loop can't read heartbeats, so it can look like a lost control connection.
  const lagMs = now - lastCheck - 500;
  lastCheck = now;
  if (lagMs >= SLOW_MS) warn('event loop blocked', { lagMs });
  if (running && now - running.startedAt >= running.warnAfter) {
    warn('operation stalled', { label: running.label, runMs: now - running.startedAt, queued });
    running.warnAfter *= 2;
  }
  if (lastHeartbeat && !healthy()) {
    // Log the drop before clearing the heartbeat time it reports.
    failClosed('Control heartbeat expired');
    lastHeartbeat = 0;
  }
}, 500).unref();
publicServer.listen(Number(process.env.VOICE_PORT ?? 9100), host);
controlServer.listen(Number(process.env.VOICE_CONTROL_PORT ?? 9101), process.env.VOICE_CONTROL_ADDRESS ?? '127.0.0.1');
log('service started', { pid: process.pid });
function shutdown(signal) {
  failClosed(`Voice service shutdown (${signal})`);
  for (const { worker } of workers) worker.close();
  process.exit(0);
}
process.on('SIGINT', shutdown);
process.on('SIGTERM', shutdown);
