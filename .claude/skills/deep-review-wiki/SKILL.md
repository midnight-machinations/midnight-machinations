---
name: deep-review-wiki
description: Wiki lens for reviewing Midnight Machinations changes. Checks wiki text against the server code for literal accuracy, keyword usage, completeness (visits, priorities, interactions), and newly coined keywords. Read by deep-review-find (used by the deep-review and deep-review-fix skills); can also be run alone on wiki edits.
disable-model-invocation: true
---

# Wiki lens

The wiki is the rules of the game: players make decisions from it. Text that is loose, incomplete, or uses a keyword in a sense other than its defined one is a real defect, not a nit.

Write each finding as:
`- [CONFIRMED|PLAUSIBLE] [blocker|major|minor|nit] <file>:<line> — <claim>. Scenario: <what a player would wrongly believe or not know>. Fix: <new wording, or "design question">.`

## Where the wiki lives

- `client/src/resources/lang/en_us.json`: article text.
  - Roles: `wiki.article.role.<role>.{reminder,guide,abilities,attributes,extra,exampleAlibi,lore}`
  - Modifiers: `wiki.article.modifier.<id>.*`
  - Standard articles: `wiki.article.standard.<name>.{title,title:var.N,text}`; categories: `wiki.category.*`
- `client/src/resources/roles.json`: each role's `chatMessages` (shown on its wiki page).
- `client/src/resources/keywords.json`: manual keyword styling and links.
- `client/src/components/StyledText.tsx`: auto-links every article title and its `title:var.N` variants, and every role name, wherever that text appears in translated strings.
- `client/src/components/WikiArticleLink.tsx`: standard articles are derived from the `wiki.article.standard.*` keys.
- Joke languages (`dyslexic.json`, `broken_keyboard.json`) follow existing practice; don't hand-translate.

## 1. Literal accuracy

Read the wiki text literally, as a rules lawyer would, then check each claim against the server code (the role file in `server/src/game/role/`, its controllers, `on_midnight` priorities, components it uses). Flag every sentence that is false under a literal reading, even if the intended meaning is clear. Typical problems: "kills" for something that is an attack (which can be protected), "blocks" for roleblock vs. wardblock, "learns" when the result can be tampered with, "always"/"never" with exceptions, "a player" vs. "another player" (can it target itself?), "each night" when night 1 or some nights are excluded, numbers and rounding that differ from the code.

## 2. Keyword usage

Every game term must be used in exactly the sense its own article defines: attack, protect, visit, roleblock, wardblock, possess, transport, convert, investigate, aura, obscured, detained, and the rest. Look up the article (`wiki.article.standard.<term>.text`) when unsure. If the text uses a term loosely, either reword or, if the role truly breaks the definition, the article needs an exception: say which.

## 3. Completeness

A player should be able to answer from the wiki anything they would wonder about during play. Only the `reminder` may be vague. Check that the role's articles together state:
- **Visits:** whether each ability visits, whom, and which visit flags apply (`server/src/game/components/night_visits/visit.rs`: attack, wardblock immune, transport immune, investigate immune, indirect). Does the visit show up to Lookout/Tracker? Can it be transported or redirected? Does it trigger traps?
- **Timing and priority:** when it resolves relative to other abilities (`OnMidnightPriority` in `server/src/game/event/on_midnight.rs`), what happens if the target dies, is protected, roleblocked, transported, possessed, or jailed first.
- **Information:** exactly what the user and the target are told, including the chat messages (`roles.json` `chatMessages` matches what the server sends), and what others can observe.
- **Limits:** uses, cooldowns, targeting restrictions (self, dead, same faction, same target twice), what happens on conversion or role change, and win condition.
- **Immunities and attributes:** control immunity, roleblock immunity, defense, aura, appearing in chat groups; anything special in `server/src/game/role/mod.rs` lists.
- **Interactions** with roles the change touches, and any new mechanic's effect on existing roles whose wiki text is now incomplete or wrong.

If behavior changed in the PR but the wiki wasn't updated, every now-false sentence is a finding.

## 4. Newly coined keywords

For each new term (a new standard article, a new `keywords.json` entry, or a recurring capitalized term):
- It has its own wiki article or links to an existing one (`keywords.json` `link`); a term used in role text without a definition is a finding.
- **Necessary:** could an existing term say this? Prefer existing vocabulary.
- **Useful:** is it used in more than one place, or likely to be?
- **Apt:** does the word mean what it says to a new player? Does it clash with its everyday meaning?
- **Not better reserved:** is the word or phrase a better fit for a different mechanic, or one likely in future (check the issues for planned features)? Taking a broad word like "curse" or "mark" for a narrow mechanic costs it for later.
- **Auto-link side effects:** article titles and `title:var.N` variants become links everywhere they appear. Search `en_us.json` for the new title and variants as plain words: a common word will turn into a link in unrelated sentences.

Questions of necessity, aptness, and reservation are design calls: record them, don't rename in a review commit.

## Fixing

Fix accuracy, keyword misuse, and missing facts directly in `en_us.json` (and `roles.json` `chatMessages`), matching the tone and markdown of neighboring articles. One `docs(wiki): <role or article>` commit per article, with each changed claim enumerated in the body. Run `pnpm build` in `client/` to catch broken JSON.
