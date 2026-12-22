---
name: deep-review-ai
description: Context-economy lens for reviewing AI-related changes in Midnight Machinations, such as skills, AGENTS.md/CLAUDE.md, prompts, and subagent definitions. Checks that instructions are specialized, loaded only when needed, accurate, and cheap. Read by deep-review-find (used by the deep-review and deep-review-fix skills); can also be run alone.
disable-model-invocation: true
---

# Context-economy lens

AI instructions cost context every time they load, and context spent on irrelevant text makes the agent worse at the task in front of it. Review them like code: correct, specialized, and loaded only when needed.

Write each finding as:
`- [CONFIRMED|PLAUSIBLE] [blocker|major|minor|nit] <file>:<line> — <claim>. Scenario: <what the agent wastes or gets wrong>. Fix: <smallest fix, or "design question">.`

## 1. Load cost

- **Always-loaded text** (`AGENTS.md`, `CLAUDE.md`, and every model-invocable skill's `description`) is paid in every session. It should hold only what most sessions need. Task-specific detail belongs in a skill or a file a skill points to.
- **Skill descriptions** should say what the skill does and when to use it in one or two sentences: enough to trigger correctly, no more.
- **Skills only invoked by other skills** or only run by the user should set `disable-model-invocation: true`, so their descriptions aren't loaded into every session. The orchestrating skill then reads them by path.
- **Large skills** should split rarely needed parts into separate files read on demand (progressive disclosure), and use scripts for deterministic steps instead of prose the agent must follow by hand.

## 2. Specialization

- Each skill has one job. A skill covering several unrelated tasks forces every invocation to load all of them.
- No duplication between skills, or between a skill and `AGENTS.md` / `.github/copilot-instructions.md`: point to the existing source instead of copying it, so they can't drift apart.
- Subagent use is justified: a subagent for a wide search or an independent parallel lens saves the main context; a subagent for a small, sequential task only adds start-up cost. Lightweight work should name a cheaper model.
- Subagent prompts are self-contained (they start cold) and ask for a compact, fixed return format.

## 3. Accuracy

- Every command, path, file name, flag, and script mentioned exists and works as described. Check them (`ls`, `--help`, running the script on a sample).
- Instructions match current repo conventions and don't contradict `AGENTS.md`.
- Triggers are right: the description would make the skill load for the intended requests, and not for unrelated ones.

## 4. Safety

- Outward-facing or destructive steps (pushing, force-pushing, editing PRs, deleting branches or worktrees, posting comments) are explicit about when they happen and guarded (fetch and compare before push, never force).
- No secrets, personal data, or machine-specific absolute paths in committed instructions.

## Fixing

Fix inaccurate paths and commands, add `disable-model-invocation` where clearly appropriate, trim duplicated text by pointing to its source. Restructuring a skill's design is a follow-up for the author.
