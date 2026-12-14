---
name: deep-review-find
description: Finding phase of a deep PR review for Midnight Machinations. Collects intent, runs baseline checks, maps the change into units, reviews each through focused lenses (correctness, security/trust boundary, wiki, code quality, AI context economy), and verifies every finding. Writes verified findings to the scratchpad and changes nothing on GitHub. Read by the deep-review and deep-review-fix skills; can also be run alone.
disable-model-invocation: true
---

# Deep review: find issues

This skill finds real problems in a PR and proves them. It changes nothing on GitHub and pushes nothing. What happens to the findings is up to the skill that called it: `deep-review` posts them as a PR review, `deep-review-fix` fixes them on the PR branch. Run alone, report the findings to the user.

Every finding is either **confirmed** (failing test, reproduction, or a step-by-step trace with file:line) or **plausible** (with what would confirm it). Drop anything you can't back up.

The review lenses live in sub-skills that you read only when the change needs them (see step 4). Keep your own context lean: read diffs one unit at a time, send check output to files and read only failures, and hand wide searches to subagents.

## Ground rules

- Work in a separate worktree, never in the user's checkout.
- Don't redesign. A finding that would change how a feature behaves or is designed is a **design question**, not a defect. In this game that includes what a role can see, learn, or do, even when it looks like an information leak: it may be intended, so ask rather than call it a bug.
- Large refactors, renames of newly coined keywords, and anything you're unsure the author wants are also design questions or follow-ups.

## 1. Intent and recon

```bash
gh pr view <n> --json number,title,body,author,baseRefName,headRefName,headRefOid,isCrossRepository,maintainerCanModify,closingIssuesReferences,commits,files,additions,deletions,statusCheckRollup,reviews,comments
git fetch origin
git diff --stat origin/<base>...origin/<head>
```

Record `headRefOid`: it is the commit you are reviewing, and the caller needs it.

Collect the intent before reading code, and write a short intent summary to the scratchpad (`intent.md`):
- The PR description and linked issues (`gh issue view <m>`), and existing review comments, including inline ones (`gh api 'repos/{owner}/{repo}/pulls/<n>/comments' --paginate`), so you don't repeat what's been raised.
- The original prompts, if the PR was written with Claude Code on this machine. This prints only the typed prompts from sessions on that branch, truncated:
  ```bash
  python3 .claude/skills/deep-review-find/scripts/intent_prompts.py <head>
  ```
- Earlier deep-review runs: a `## Deep Review` section in the body, review commits (`git log --grep='^Deep-Review:' origin/<base>..origin/<head>`), and PR reviews whose body contains `<!-- deep-review-review -->`. On a re-run, re-check each earlier open item: drop it if resolved, keep it if not, and note which ones were raised before.

If the base isn't `main`, CI may not have run (the `.github/workflows/checks-*.yml` workflows trigger only on PRs into `main`, and the root `pnpm test` isn't in CI at all). Don't take a green check as evidence.

## 2. Set up and baseline

```bash
git worktree add --detach <path> <headRefOid>     # or scripts/new-worktree.sh if you'll run the app
```

A detached worktree works even if the head branch is checked out elsewhere. If the user's local copy of the branch is ahead of `origin/<head>`, stop and ask: you would be reviewing a stale head.

Run the baseline checks in the background, each to its own file in the scratchpad, and read only the summary lines and failures:

- `server/`: `cargo test`, `cargo clippy --all-targets`
- `client/`: `pnpm install --frozen-lockfile`, `pnpm build`
- root: `pnpm test`

If something fails, check whether it fails on the base too, and note whether the PR caused it. Write the results to `baseline.md`.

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

Leave the failing tests in the worktree, uncommitted, and name each one in its finding.

## Output

Rewrite `findings.md` so it holds only the surviving findings, most severe first, one per item:

```
- [CONFIRMED|PLAUSIBLE] [blocker|major|minor|nit|question] <file>:<line> — <claim>. Scenario: <inputs/state → failure>. Evidence: <test name, or trace with file:line, or "to confirm: …">. Fix: <smallest fix, or "design question: <options>">. <"Raised before" if an earlier run already had it.>
```

`<line>` is the line number at the reviewed head (`headRefOid`), in the new version of the file. Use `question` as the severity for design questions and follow-ups. Add a short **Reviewer notes** list at the end for things a human reviewer should know that aren't findings: risky areas, untested paths, checks that failed before the PR, CI caveats.

Hand back to the caller: the scratchpad paths (`intent.md`, `map.md`, `baseline.md`, `findings.md`), the worktree path, and the reviewed `headRefOid`. Leave the worktree in place: the caller removes it. Run alone, summarize the findings for the user and then remove the worktree.
