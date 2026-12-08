// Connects to a game server and checks that the serverVersion packet it sends
// on connect carries the expected version. Retries while the server starts.
// Usage: node expect-server-version.mjs <ws url> <expected version>
const [url, expected] = process.argv.slice(2);
if (!url || expected === undefined) {
    console.error("Usage: node expect-server-version.mjs <ws url> <expected version>");
    process.exit(2);
}

function receiveVersion() {
    return new Promise((resolve) => {
        const ws = new WebSocket(url);
        const timer = setTimeout(() => { ws.close(); resolve(null); }, 5000);
        ws.onmessage = (event) => {
            const packet = JSON.parse(event.data);
            if (packet.type !== "serverVersion") return;
            clearTimeout(timer);
            ws.close();
            resolve(packet.version);
        };
        ws.onerror = () => { clearTimeout(timer); resolve(null); };
    });
}

const deadline = Date.now() + 60_000;
while (Date.now() < deadline) {
    const version = await receiveVersion();
    if (version !== null) {
        if (version === expected) {
            console.log(`Server sent version ${version}`);
            process.exit(0);
        }
        console.error(`Server sent version ${version}, expected ${expected}`);
        process.exit(1);
    }
    await new Promise((resolve) => setTimeout(resolve, 2000));
}
console.error(`No serverVersion packet from ${url} within 60 seconds`);
process.exit(1);
