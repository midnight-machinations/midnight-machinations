---
name: deep-review-security
description: Security and robustness lens for reviewing Midnight Machinations changes. Covers custom-client attacks on client-side rules, information the server sends but shouldn't, input validation, and panics. Read by deep-review-find (used by the deep-review and deep-review-fix skills); can also be run alone on a diff.
disable-model-invocation: true
---

# Security lens

The client is open source. Assume an attacker runs a modified client that sends any packet at any time with any field values, and reads every byte the server sends, including fields the UI hides. Only server-side checks count.

Write each finding as:
`- [CONFIRMED|PLAUSIBLE] [blocker|major|minor|nit] <file>:<line> — <claim>. Scenario: <inputs/state → failure>. Fix: <smallest fix, or "design question">.`

## 1. Rules enforced only on the client

For each rule the change adds or relies on (who can act, when, how often, on whom, how many), find where the **server** enforces it. If only the client checks it (a disabled button, a filtered dropdown, a hidden menu, a `canSelect` in TSX), a custom client bypasses it: that's a finding.

Check in the server handler (`server/src/game/on_client_message.rs`, `server/src/lobby/on_client_message.rs`, `server/src/room/`, controller selection and validation in `server/src/game/controllers/`):
- **Who:** host-only actions check the host; dead players, spectators, possessed or jailed players can't act unless intended.
- **When:** phase checks; an action meant for night can't be sent by day or after game end.
- **What:** selections are validated against the controller's allowed set on the server (`ControllerParametersMap`, available selections), not just shown that way in the UI.
- **How often:** repeated packets can't double-apply an effect, bypass a use limit, or spam chat, voice signaling, or lobby updates without limit.

## 2. Information sent to clients

In a social deduction game, leaking hidden information to the wrong client breaks the game even if no UI shows it. For each new or changed field in `ToClientPacket`, chat message variants, role state, or controller parameters:
- Who receives it? Trace `send_to`, `send_packet`, `add_private_chat_message`, `add_message_to_chat_group`, spectator broadcasts, and whatever is sent on reconnect or join.
- Could it reveal a role, alignment, night action, target, private chat, possession, or whether an ability was used, to someone who shouldn't know yet?
- Does role state sent to a player carry more than that player should know (other players' targets, hidden counters, RNG outcomes)?
- Do lobby and spectator packets expose names, IDs, or host-only data?
- Is the information also in a debug path, an error message, or a `Debug` derive that reaches the client?

Before calling a leak, check that the role isn't meant to learn it (wiki text, issue, PR intent). If it's arguably intended, record it as a design question instead of fixing it.

## 3. Input validation and sanitization

- Indexes, `PlayerReference`s, role outline indexes, and IDs from clients are range-checked before use (`PlayerReference::new` vs. unchecked constructors, `Vec` indexing with client data).
- String inputs (names, chat, lobby settings, custom role lists) have length limits and are trimmed or filtered as existing code does; check that names can't impersonate system messages or other players (Unicode lookalikes, zero-width characters, newlines).
- Numbers from clients: negative, huge, or zero values; `as` casts that truncate or wrap.
- On the client: user or other-player text isn't rendered as HTML (`dangerouslySetInnerHTML`, `innerHTML`, markdown renderers) without sanitization; `StyledText` keyword parsing can't be abused to inject links or styling.

## 4. Panics and denial of service

- `unwrap`, `expect`, indexing, slicing, `unreachable!`, division and arithmetic overflow on any path reachable from client data or unusual game states. One bad packet must not crash the server or a room.
- Unbounded loops, recursion, or allocation driven by client data (large role lists, many selections, repeated joins).
- Locks held across awaits, or lock ordering that could deadlock in `server/src/` async code.

## 5. Dependencies and deploy

New dependencies (Cargo or pnpm) are needed and maintained; lockfiles updated with the right tool; no secrets in committed `.env` files (they are committed, so they must hold only defaults); Dockerfiles and workflows still build what they should.

## Fixing

Fix with a server-side check that matches existing validation style, and a test in `server/tests/` that sends the bad packet or reaches the bad state and asserts it is rejected or harmless. Don't remove client-side checks: they are still good UX.
