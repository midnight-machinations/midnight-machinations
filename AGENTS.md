# AGENTS.md

Midnight Machinations (formerly Mafia) is a multiplayer social deduction game.

- `server/`: Rust WebSocket server and game logic (Cargo)
- `client/`: TypeScript/React frontend (Vite, pnpm)
- `generate/`: Python code generation utilities

## Commands

All development services (from the repository root, after installing client/voice dependencies and configuring local voice):
```bash
pnpm start  # client, Rust server, and voice; Ctrl+C stops all three
pnpm test         # development launcher checks
```
The root launcher has no dependencies. It reports missing setup instead of installing or configuring automatically. Use pnpm for both client and voice dependencies. Each service has its own pnpm lockfile; do not generate npm lockfiles.

Client (from `client/`):
```bash
corepack enable
pnpm install --frozen-lockfile
pnpm dev          # dev server, default http://localhost:3000; add --no-open (not --open=false) to skip opening a browser
pnpm build        # type-checks (tsc) and builds; run this to check for type errors
```

Server (from `server/`):
```bash
cargo run         # WebSocket server, default ws://localhost:9000
cargo test
cargo clippy      # CI runs clippy; keep it clean
```

After making changes, run `cargo clippy` / `cargo test` for server changes and `pnpm build` for client changes.

## Configuration

- `server/.env` sets `WS_ADDRESS` (the address the server binds to). `client/.env` sets `VITE_WS_ADDRESS` (the address the client connects to). Both files are committed.
- To override them for one checkout, use the gitignored `server/.env.local` and `client/.env.local`. `client/.env.local` can also set `CLIENT_PORT` for the Vite dev server.

## Worktrees

To create a worktree that can run at the same time as other checkouts, use `scripts/new-worktree.sh <path> <branch> [port-offset]`. It gives the worktree its own ports through the `.env.local` files. Claude Code users can run the `new-worktree` skill (`.claude/skills/new-worktree/`) instead.

## Comments

New code should have almost no comments. Before writing one, try these in order, and write the comment only if none of them works:

1. **Rename.** If a comment explains what a variable, function, or block is, give it a name that says so.
2. **Simplify.** If code needs a comment to be followed, it is too complex. Split it into smaller, well-named functions or remove the cleverness.
3. **Enforce the invariant.** If a comment says "must", "never", "always", or "assumes", make the code enforce it instead: a type, an enum, a newtype, a constructor that validates, an assertion, or a test. On the server, never assert on data a client can send: any panic shuts down the whole server.
4. **Leave it out.** If a developer working in this area would already know it, or it restates what the code does, don't write it.

A comment is justified only for what the code cannot say: why a non-obvious choice was made (an external constraint, a browser or library bug, a game rule that looks wrong but is intended) when a reader would otherwise "fix" it. Keep such comments to one or two lines.

Don't add comments that narrate the change ("now uses X", "fixed bug"), mark sections, label obvious steps, or document every function by habit. Doc comments are fine where a public API's behavior isn't clear from its signature. When you edit code, don't add comments to code you didn't write, and update or delete comments your change makes wrong.

## Server

- Gate a role's charges and night restrictions (charge used, night 1, uses left) in `controller_parameters_map` with `add_grayed_out_condition`, not with early returns in `on_midnight`. A grayed-out controller rejects input and resets to its default selection, so no visit is created and `on_midnight` never sees a target. Don't add a matching check to `on_midnight`, and don't flag a missing one as a bug.

## Frontend

- Components read game state through the hooks in `client/src/components/useHooks.tsx` (`useGameState`, `usePlayerState`, …) and pass values such as the player index down as arguments. Don't read `GAME_MANAGER.state` directly: direct reads never re-render. A hook re-renders only on the packet types passed as its `events` argument; without them it reads the value once. Use `GAME_MANAGER` only to send packets or controller inputs, or where no hook can work, like code outside React.

## Guides

`.github/copilot-instructions.md` has step-by-step checklists for adding new roles and new chat messages on both the server and the client. Follow it when doing either.
