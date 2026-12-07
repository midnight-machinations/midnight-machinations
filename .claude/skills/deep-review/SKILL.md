---
name: deep-review
description: Deep review of a pull request that also fixes what it finds on the PR branch. Maps the change, reviews it through focused lenses (correctness, security/trust boundary, wiki, code quality, AI context economy), confirms each finding, commits fixes and tests to the PR branch, and records unfixed findings and a run stamp in the PR description. Use when asked to deep-review, thoroughly review, harden, or "review and fix" a PR.
---

# Deep review

A deep review finds real problems, proves them, fixes what is safe to fix **on the PR branch**, and records everything else in the PR description. Every finding is either **confirmed** (failing test, reproduction, or a step-by-step trace with file:line) or **plausible** (with what would confirm it). Drop anything you can't back up.

This file is the orchestrator. The review lenses live in sub-skills that you read only when the change needs them (see step 4). Keep your own context lean: read diffs one unit at a time, send check output to files and read only failures, and hand wide searches to subagents.

## Ground rules

- Work in a separate worktree, never in the user's checkout.
- Fixes are commits on the PR's head branch, pushed with an explicit refspec, never forced.
- Fix defects and add robustness (tests, validation, error handling, wiki accuracy, small local cleanups). Don't redesign. Anything that changes how a feature behaves or is designed becomes a question in the PR description instead. In this game that includes changes to what a role can see, learn, or do, even when it looks like an information leak: it may be intended, so ask rather than fix.
- Large refactors, renames of newly coined keywords, and anything you're unsure the author wants also go in the PR description, not in commits.

## 1. Intent and recon

```bash
gh pr view <n> --json number,title,body,author,baseRefName,headRefName,headRefOid,isCrossRepository,maintainerCanModify,closingIssuesReferences,commits,files,additions,deletions,statusCheckRollup,reviews,comments
git fetch origin
git diff --stat origin/<base>...origin/<head>
```

Collect the intent before reading code, and write a short intent summary to the scratchpad (`intent.md`):
- The PR description and linked issues (`gh issue view <m>`), and existing review comments, so you don't repeat what's been raised.
- The original prompts, if the PR was written with Claude Code on this machine. This prints only the typed prompts from sessions on that branch, truncated:
  ```bash
  python3 .claude/skills/deep-review/scripts/intent_prompts.py <head>
  ```
- An existing `## Deep Review` section in the body, and earlier review commits (`git log --grep='^Deep-Review:' origin/<base>..origin/<head>`). On a re-run, re-check each earlier open item: drop it if resolved, keep it if not.

If the base isn't `main`, CI may not have run (the `.github/workflows/checks-*.yml` workflows trigger only on PRs into `main`, and the root `pnpm test` isn't in CI at all). Don't take a green check as evidence.

## 2. Set up and baseline

```bash
git worktree add --detach <path> origin/<head>     # or scripts/new-worktree.sh if you'll run the app
```

A detached worktree works even if the head branch is checked out elsewhere. If the user's local copy of the branch is ahead of `origin/<head>`, stop and ask: you would be reviewing a stale head.

Run the baseline checks in the background, each to its own file in the scratchpad, and read only the summary lines and failures:

- `server/`: `cargo test`, `cargo clippy --all-targets`
- `client/`: `pnpm install --frozen-lockfile`, `pnpm build`
- root: `pnpm test`

If something fails, check whether it fails on the base too, and note whether the PR caused it.

## 3. Map the change

Group the changed files into **change units**: one feature or fix each, with all of its server, client, wiki and test files. Write a table to the scratchpad (`map.md`): unit, files, purpose, risk, lenses.

High risk: client packet handlers (`on_client_message.rs`, `lobby/on_client_message.rs`, `controller_selection`, voice signaling); anything deciding what a player may see (chat groups, spectators, possession, role reveal, `send_to`, visibility); wire protocol (`packet.rs` ↔ `client/src/game/packet.tsx`, `gameState.d.tsx`, `messageListener.tsx`); deleted code (list each removed behavior and check it was meant to go); build, deploy and dependency files.

Assign lenses per unit:

| Lens | When | Sub-skill |
| --- | --- | --- |
| Correctness | always | step 4 below |
| Security / trust boundary | server code, packets, visibility, client-enforced rules, inputs | `.claude/skills/deep-review-security/SKILL.md` |
| Wiki | `lang/*.json`, `roles.json`, `keywords.json`, wiki components, or any change to player-visible game behavior | `.claude/skills/deep-review-wiki/SKILL.md` |
| Quality | always, scaled to the size of the change | `.claude/skills/deep-review-quality/SKILL.md` |
| Context economy | skills, `AGENTS.md`/`CLAUDE.md`, prompts, subagent definitions, `.claude/` | `.claude/skills/deep-review-ai/SKILL.md` |

A gameplay change with no wiki edit still gets the wiki lens: the missing wiki update is the finding.

## 4. Review

**Small PR** (roughly under 600 changed lines and at most two high-risk units): review inline. For each unit, read the sub-skills its lenses need, then the full functions involved and their callers, not just the hunks.

**Large PR**: keep correctness and the high-risk units yourself, and give the other lens × unit pairs to subagents in parallel, one per lens. Use `general-purpose` with `model: "sonnet"` for quality, wiki, and context economy; let the security lens inherit your model. Use `Explore` for "find every consumer of X" questions. Each prompt gives: the intent summary, the unit's file list and diff range, the path of the sub-skill to read and follow, and this return format, nothing else:

```
- [CONFIRMED|PLAUSIBLE] [blocker|major|minor|nit] <file>:<line> — <claim>. Scenario: <inputs/state → failure>. Fix: <smallest fix, or "design question">.
```

Subagent findings are candidates. Verify them yourself in step 5.

### Correctness lens (always)

1. **Intent vs. behavior.** Follow each user action → client → packet → server handler → state change → what each client receives. Does it match `intent.md`?
2. **Logic and control flow.** Branch conditions, early returns, match arms that silently do nothing, ordering against `OnMidnightPriority` and other priorities, event listeners firing in the right phase.
3. **Edge cases.** Empty lists, `None`, single-player or all-dead games, off-by-one, overflow and underflow, `as` casts, dead/possessed/converted/transported players, reconnects, host leaving, phase changes mid-action, game end.
4. **Error handling and fallbacks.** Does a failure degrade gracefully or crash? `unwrap`/`expect` reachable from client data is a blocker. Client: missing data, failed fetches, unknown enum variants.
5. **Protocol parity.** Each serde change needs the matching TS type and handler. Check `#[serde(rename_all…)]`/`tag` against the TS field names; `tsc` won't catch a mismatch.
6. **Client lifecycle.** React effects without cleanup, stale closures, listeners added each render, key handlers firing while typing.
7. **i18n.** Each `translate("…")` key exists in `en_us.json`; removed keys aren't still used; joke languages follow existing practice.
8. **Tests.** Do they call the real code (not a copy, not a regex over source)? Would each fail if its bug came back? Which high-risk behaviors have none? Server tests go in `server/tests/` using `server/tests/kit`.
9. **Conventions.** `.github/copilot-instructions.md` checklists for new roles and chat messages.

Write each candidate as you go, in the return format above, to `findings.md` in the scratchpad.

## 5. Verify

For each candidate: write a failing test where you can and confirm it fails at the PR head; otherwise trace the exact path with file:line, or reproduce it in the running app (`run` skill). Mark CONFIRMED or PLAUSIBLE, or drop it. Severity: **blocker** (crash, exploit, info leak, data loss, broken build), **major** (wrong in common cases), **minor** (edge case), **nit** (only if cheap and certain).

Then sort each surviving finding into **fix** (confirmed, safe, inside the ground rules) or **record** (plausible, design question, follow-up, or out of scope).

## 6. Fix and harden

In the worktree, for each finding to fix:
1. Add or keep its regression test.
2. Make the smallest fix that matches the surrounding code.
3. Run the checks for that area, then commit. One commit per fix or per closely related group, so the author can revert any one of them. The message enumerates every change:

```
fix(<area>): <what>

- <change 1>: <the bug scenario it fixes>
- <change 2>: ...
- Test: <test name> covers <scenario>

Deep-Review: <YYYY-MM-DD>
Co-Authored-By: ...
```

Use `test(<area>)`, `docs(wiki)`, or `refactor(<area>)` as the type when that's what the commit is. Then harden: add tests for untested high-risk behavior (especially server-side permission and visibility checks), and replace copy-the-logic or regex-over-source tests with real ones where that's cheap.

Re-run all baseline checks and compare. Don't push anything that makes a check worse.

## 7. Push

If there are commits:
1. `git fetch origin` and check `origin/<head>` still equals the `headRefOid` you reviewed. If it moved, rebase your commits onto it and re-run the checks.
2. Same-repo PR, or `maintainerCanModify` true: `git push origin HEAD:refs/heads/<head>` (for a fork, push to the fork's remote URL). Never force.
3. If you can't push, push to `deep-review/pr-<n>` instead and say so under Reviewer notes in the PR description.

## 8. Update the PR description

Follow `.claude/skills/deep-review/pr-description.md`. It covers the `## Deep Review` section (merged with earlier runs), the run stamp, and the helper script that edits the body safely.

## 9. Report to the user

In the terminal, briefly: verdict (ready / ready with these fixes / needs author work), the commits pushed (hash and subject), the count of recorded items, check results before and after, and the PR link. Remove the worktree when done (`git worktree remove <path>`).
