import { test } from 'node:test';
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { WebSocket } from 'ws';

// Runs the real service, so a crash in a socket handler shows up as an exit.
async function startService() {
  const base = 20000 + Math.floor(Math.random() * 20000);
  const env = { ...process.env, VOICE_CONTROL_SECRET: 'test-secret', VOICE_PORT: String(base),
    VOICE_CONTROL_PORT: String(base + 1), VOICE_MEDIA_PORT: String(base + 2) };
  delete env.VOICE_ALLOWED_ORIGINS;
  const child = spawn(process.execPath, ['src/server.mjs'], { cwd: new URL('..', import.meta.url), env, stdio: ['ignore', 'pipe', 'inherit'] });
  let output = '';
  child.stdout.on('data', chunk => { output += chunk; });
  while (!output.includes('service started')) {
    if (child.exitCode !== null) throw new Error(`Voice service exited early: ${output}`);
    await new Promise(resolve => setTimeout(resolve, 50));
  }
  return { child, url: `ws://127.0.0.1:${base}` };
}

test('non-object signaling messages are rejected without crashing the service', async () => {
  const { child, url } = await startService();
  try {
    for (const payload of ['null', '5', '"text"', '[]']) {
      const socket = new WebSocket(url);
      await once(socket, 'open');
      socket.send(payload);
      const [code] = await once(socket, 'close');
      assert.equal(code, 1008, `payload ${payload}`);
    }
    await new Promise(resolve => setTimeout(resolve, 100));
    assert.equal(child.exitCode, null, 'voice service is still running');
  } finally {
    child.kill('SIGTERM');
    if (child.exitCode === null) await once(child, 'exit');
  }
});

test('pings are answered even before the game server connects', async () => {
  const { child, url } = await startService();
  try {
    const socket = new WebSocket(url);
    await once(socket, 'open');
    socket.send(JSON.stringify({ id: 1, action: 'ping' }));
    const [raw] = await once(socket, 'message');
    assert.deepEqual(JSON.parse(raw.toString()), { id: 1, data: {} });
    socket.close();
  } finally {
    child.kill('SIGTERM');
    if (child.exitCode === null) await once(child, 'exit');
  }
});
