# Updating the PR description

The deep review owns two blocks at the bottom of the PR body. Everything else in the body is the author's: don't touch it. `scripts/pr_body.py` (next to this file) finds and replaces only these blocks, using HTML comment markers.

## 1. Fetch the body and the earlier section

```bash
S=<scratchpad>; SK=.claude/skills/deep-review-fix/scripts
gh pr view <n> --json body -q .body > $S/body.md
python3 $SK/pr_body.py extract $S/body.md > $S/old-section.md
```

## 2. Write the new section

Merge `old-section.md` with this run's recorded findings into `$S/section.md`:
- Keep earlier items that are still open. Drop items this run fixed or that the author has since resolved. Rewrite items whose details changed.
- If an earlier item was answered in PR comments, drop it, or move the remaining part to a follow-up.
- Leave out any subsection with no items. If nothing is left at all, leave `section.md` empty: the script then removes the section.

Format:

```markdown
## Deep Review

### Unanswered questions / follow-ups / design considerations
- **<short title>** (`path/file.rs:123`): <the question or design consideration, and the options you see>. <Why it wasn't changed: design decision, behavior change, needs author intent, out of scope.>

### Reviewer notes
- **[PLAUSIBLE, minor] <short title>** (`path/file.tsx:45`): <claim>. Scenario: <inputs/state → failure>. To confirm: <test or check>.
- **<note>**: <things a human reviewer should look at: risky areas, untested paths, checks that failed before the PR, CI caveats, a push that went to `deep-review/pr-<n>` instead of the head branch>.
```

What goes where:
- **Questions / follow-ups / design considerations**: anything that needs the author's decision. Behavior or balance changes, information a role learns that may or may not be intended, newly coined keywords that may be better used elsewhere, refactors too large for a review commit, follow-up work for another PR.
- **Reviewer notes**: plausible but unconfirmed defects, confirmed defects you deliberately left (with the reason), and orientation for the human reviewer.

Each item is self-contained, one or two sentences, with a file:line. Don't list what was fixed here: the commits enumerate that.

## 3. Write the stamp and apply

The stamp is one line in small text. Use UTC from `date -u '+%Y-%m-%d %H:%M UTC'`:

```
Deep review run 2026-12-05 14:32 UTC on <short head sha> · <k> fix commits (<first sha>..<last sha>) · <m> open items
```

Write "no changes" in place of the commit part when nothing was committed.

```bash
python3 $SK/pr_body.py apply $S/body.md --section $S/section.md --stamp "<stamp text>" > $S/new-body.md
diff $S/body.md $S/new-body.md      # only the bottom blocks should differ
gh pr edit <n> --body-file $S/new-body.md
```

The stamp block keeps the last five runs, newest last, so re-runs show their history without growing the body.
