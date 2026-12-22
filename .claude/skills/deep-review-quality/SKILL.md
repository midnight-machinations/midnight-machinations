---
name: deep-review-quality
description: Code quality lens for reviewing Midnight Machinations changes. Covers maintainability, coupling, duplication, technical debt, type-enforced invariants, architecture impact, and test coverage. Read by deep-review-find (used by the deep-review and deep-review-fix skills); can also be run alone on a diff.
disable-model-invocation: true
---

# Quality lens

Look for problems that will cost the project later, not style preferences. A finding names the concrete future cost: the next bug it invites, the change it makes harder, the place someone will forget to update.

Write each finding as:
`- [CONFIRMED|PLAUSIBLE] [blocker|major|minor|nit] <file>:<line> — <claim>. Scenario: <the future change or bug this causes>. Fix: <smallest fix, or "design question">.`

## 1. Duplication (DRY)

- Logic copied from an existing role, component, or helper instead of reusing it. Search for the existing helper before writing the finding (`server/src/game/components/`, `server/src/game/abilities_component/`, `client/src/game/`, `client/src/components/`).
- The same rule in two places that must stay in sync, especially server rule ↔ client display of that rule. Prefer one source of truth (server sends it, client renders it).
- Repeated match arms or JSON entries that a table, macro, or shared function would remove. Only flag when the duplication is real and growing, not two similar lines.

## 2. Coupling and architecture

- A role reaching into another role's internals, or a component knowing about specific roles, where an event, tag, or component trait already exists for that purpose.
- New global state, new special cases in core loops (`phase.rs`, `game/mod.rs`, `on_client_message.rs`), or `if role == X` checks in shared code.
- Layering: game logic in the client, presentation decisions in the server, packet shapes that mirror internal structs so that refactors break the protocol.
- For large changes: does it fit the existing patterns (components, event listeners, controllers), or add a parallel mechanism? Note the impact on future roles and modifiers.

## 3. Type enforcement of invariants

Where reasonable, the type system should make invalid states unrepresentable:
- A `bool` pair or `Option` combo that allows impossible states → an enum.
- Raw indexes or `u8` IDs passed around → existing newtypes (`PlayerReference`, `RoleOutlineReference`, etc.).
- Stringly-typed keys in TS → union types derived from data (as `WikiArticleLink` does), exhaustive `switch` with a `never` check.
- Serde enums with a catch-all where exhaustiveness would catch a missing case.
Only propose this when the change is local; record larger type refactors as follow-ups.

## 4. Maintainability and debt

- Names that don't say what the thing is, or say something else; misleading comments; dead code, commented-out code, leftover debug logging.
- New comments that break the "Comments" rules in `AGENTS.md`: ones a rename, a smaller function, or a type or test could replace, or that restate the code or narrate the change.
- Functions doing several unrelated things; deep nesting where an early return reads better.
- TODOs and hacks added without an issue or explanation.
- Magic numbers that encode a game rule without a name.
- Warnings silenced (`#[allow]`, `// @ts-ignore`, `as any`) instead of fixed.

## 5. Test coverage

- Each behavior the PR adds or changes has a test that calls the real code and would fail if the behavior broke. Server game behavior: integration tests in `server/tests/` with `server/tests/kit`.
- Tests that reimplement the logic, match source text with a regex, or assert only that nothing panicked are weak: flag them.
- Untested high-risk paths (permissions, visibility, packet handling) are findings even if the code looks right.

## Fixing

Fix duplication, naming, dead code, small type tightenings, and missing tests when the fix is local and doesn't change behavior. Commit as `refactor(<area>)` or `test(<area>)`, enumerating each change. Anything that moves code between modules, changes public types across the protocol, or needs the author's taste goes in the PR description as a follow-up.
