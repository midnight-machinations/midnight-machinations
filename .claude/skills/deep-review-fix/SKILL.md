---
name: deep-review-fix
description: Deep review of a pull request that also fixes what it finds on the PR branch. Runs the deep-review-find phase (intent, lenses for correctness, security/trust boundary, wiki, code quality, AI context economy, verification), then commits fixes and tests to the PR branch and records unfixed findings and a run stamp in the PR description. Use when asked to deep-review and fix, harden, or "review and fix" a PR. For a review that only comments, use deep-review.
---

# Deep review and fix

A deep review that fixes what is safe to fix **on the PR branch**, and records everything else in the PR description. Finding and verifying issues is shared with `deep-review`; this skill adds the fixing.

## Ground rules

- Fixes are commits on the PR's head branch, pushed with an explicit refspec, never forced.
- Fix defects and add robustness (tests, validation, error handling, wiki accuracy, small local cleanups). Don't redesign. Anything that changes how a feature behaves or is designed becomes a question in the PR description instead. In this game that includes changes to what a role can see, learn, or do, even when it looks like an information leak: it may be intended, so ask rather than fix.
- Large refactors, renames of newly coined keywords, and anything you're unsure the author wants also go in the PR description, not in commits.

## 1–5. Find and verify

Read and follow `.claude/skills/deep-review-find/SKILL.md`. It ends with verified findings in `findings.md`, the review worktree (with any failing tests uncommitted in it), and the reviewed `headRefOid`.

Then sort each finding into **fix** (confirmed, safe, inside the ground rules) or **record** (plausible, `question`, follow-up, or out of scope).

## 6. Fix and harden

In the review worktree, for each finding to fix:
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

Re-run all baseline checks and compare with `baseline.md`. Don't push anything that makes a check worse.

## 7. Push

If there are commits:
1. `git fetch origin` and check `origin/<head>` still equals the `headRefOid` you reviewed. If it moved, rebase your commits onto it and re-run the checks.
2. Same-repo PR, or `maintainerCanModify` true: `git push origin HEAD:refs/heads/<head>` (for a fork, push to the fork's remote URL). Never force.
3. If you can't push, push to `deep-review/pr-<n>` instead and say so under Reviewer notes in the PR description.

## 8. Update the PR description

Follow `.claude/skills/deep-review-fix/pr-description.md`. It covers the `## Deep Review` section (merged with earlier runs), the run stamp, and the helper script that edits the body safely.

## 9. Report to the user

In the terminal, briefly: verdict (ready / ready with these fixes / needs author work), the commits pushed (hash and subject), the count of recorded items, check results before and after, and the PR link. Remove the worktree when done (`git worktree remove <path>`).
