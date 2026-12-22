---
name: deep-review
description: Deep review of a pull request that only reports. Runs the deep-review-find phase (intent, lenses for correctness, security/trust boundary, wiki, code quality, AI context economy, verification) and posts the verified findings as a GitHub PR review with inline comments. Changes no code and pushes nothing. Use when asked to deep-review or thoroughly review a PR. To also fix the findings on the PR branch, use deep-review-fix.
---

# Deep review

A deep review that leaves the code to the author: it finds and verifies issues, then posts them as one PR review. It pushes no commits and doesn't edit the PR description. To fix findings as well, use `deep-review-fix` instead.

## 1. Find and verify

Read and follow `.claude/skills/deep-review-find/SKILL.md`. It ends with verified findings in `findings.md`, the review worktree, and the reviewed `headRefOid`.

Failing tests written to confirm findings stay in the worktree and are not pushed. Name the test in its comment, and include it as a short snippet when it is the clearest evidence.

## 2. Write the review

Write `review.json` to the scratchpad:

```json
{
  "body": "<summary>",
  "comments": [{"path": "server/src/x.rs", "line": 120, "start_line": 115, "body": "<comment>"}]
}
```

**Summary** (`body`), in this order:
- `## Deep Review` heading, then a one-line verdict: ready / ready after these fixes / needs author work.
- Counts by severity, and the baseline check results (from `baseline.md`), including checks that failed before the PR.
- **Questions / follow-ups / design considerations** that aren't tied to one line.
- **Reviewer notes** from `findings.md`.
- On a re-run, one line listing earlier deep-review items that are now resolved.

**Comments**: one per finding, on the line at the reviewed head that the finding points at. `start_line` is optional, for a range in the same hunk. Each body starts with the tags, then the claim, scenario, evidence, and suggested fix:

```markdown
**[CONFIRMED, major]** <claim>.

**Scenario:** <inputs/state → failure>.
**Evidence:** <test name, or trace with file:line>.
**Fix:** <smallest fix>.
```

For a one-line fix that is certain, you may add a GitHub ```` ```suggestion ```` block. For design questions use `**[question]**` and give the options you see; don't present them as bugs. Skip findings an earlier run already raised that are still open on the same lines. Keep each comment self-contained and short.

## 3. Post

```bash
S=<scratchpad>; SK=.claude/skills/deep-review/scripts
git diff origin/<base>...<headRefOid> > $S/diff.patch
python3 $SK/post_review.py <n> --review $S/review.json --diff $S/diff.patch --commit <headRefOid> --dry-run
python3 $SK/post_review.py <n> --review $S/review.json --diff $S/diff.patch --commit <headRefOid>
```

Check the dry run first: comments whose line isn't in the diff are moved into the body under "Outside the diff", because GitHub rejects a review with any such comment. If many were moved, re-check their line numbers against the reviewed head.

The review is always posted with event `COMMENT`: it neither approves nor requests changes. The script adds the `<!-- deep-review-review -->` marker that later runs look for.

## 4. Report to the user

In the terminal, briefly: verdict, counts by severity, check results, and the review link the script printed. Remove the worktree when done (`git worktree remove <path>`).
