// Checks that keywords.json and en_us.json agree, so every keyword links to a real
// article and every variant is reachable. StyledText looks variants up as
// `${key}:var.0`, `${key}:var.1`, ... and stops at the first missing index.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';

type KeywordDatum = { style?: string, link?: string, replacement?: string };

const readRaw = (file: string) => fs.readFileSync(new URL(`../src/${file}`, import.meta.url), 'utf8');

const LANG_FILE = 'resources/lang/en_us.json';
const KEYWORDS_FILE = 'resources/keywords.json';
const lang: Record<string, string> = JSON.parse(readRaw(LANG_FILE));
const keywords: Record<string, KeywordDatum | KeywordDatum[]> = JSON.parse(readRaw(KEYWORDS_FILE));
const roles: string[] = Object.keys(JSON.parse(readRaw('resources/roles.json')));

const VARIANT = /^(.*):var\.(\d+)$/;

function variantGroups(): Map<string, number[]> {
    const groups = new Map<string, number[]>();
    for (const key of Object.keys(lang)) {
        const match = VARIANT.exec(key);
        if (!match) continue;
        if (!groups.has(match[1])) groups.set(match[1], []);
        groups.get(match[1])!.push(Number(match[2]));
    }
    return groups;
}

// The base text and every variant, in the order StyledText reads them.
function textsOf(key: string): [string, string][] {
    const texts: [string, string][] = [];
    if (lang[key] !== undefined) texts.push([key, lang[key]]);
    for (let i = 0; lang[`${key}:var.${i}`] !== undefined; i++) texts.push([`${key}:var.${i}`, lang[`${key}:var.${i}`]]);
    return texts;
}

// Both files keep one top-level entry per line, so the first key on a line is a top-level key.
function topLevelKeyLines(file: string): Map<string, number[]> {
    const lines = new Map<string, number[]>();
    readRaw(file).split('\n').forEach((line, index) => {
        const match = /^\s*"((?:[^"\\]|\\.)*)"\s*:/.exec(line);
        if (!match) return;
        if (!lines.has(match[1])) lines.set(match[1], []);
        lines.get(match[1])!.push(index + 1);
    });
    return lines;
}

function constArray(file: string, name: string): string[] {
    const match = new RegExp(`${name}\\s*=\\s*\\[([^\\]]*)\\]`).exec(readRaw(file));
    assert.ok(match, `could not find ${name} in ${file}`);
    return [...match[1].matchAll(/"([^"]+)"/g)].map(m => m[1]);
}

const WIKI_CATEGORIES = constArray('components/Wiki.tsx', 'WIKI_CATEGORIES');
const GENERATED_ARTICLES = constArray('components/WikiArticleLink.tsx', 'GENERATED_ARTICLES');
const MODIFIERS = constArray('game/modifiers.tsx', 'MODIFIERS');
const STANDARD_ARTICLES = [...new Set(Object.keys(lang)
    .filter(key => key.startsWith('wiki.article.standard.'))
    .map(key => key.split('.')[3]))];

function linkTargetExists(link: string): boolean {
    const [type, name, ...rest] = link.split('/');
    if (rest.length > 0 || !name) return false;
    switch (type) {
        case 'standard': return `wiki.article.standard.${name}.title` in lang;
        case 'role': return `role.${name}.name` in lang;
        case 'modifier': return `wiki.article.modifier.${name}.title` in lang;
        case 'category': return WIKI_CATEGORIES.includes(name);
        case 'generated': return GENERATED_ARTICLES.includes(name);
        default: return false;
    }
}

// Every source computeKeywordData in StyledText.tsx registers, with where it links.
// It stores them by display text, so entries sharing a text overwrite each other.
function keywordSources(): { langKey: string, link: string | undefined }[] {
    const sources: { langKey: string, link: string | undefined }[] = [];
    const articles: [string, string][] = [
        ...WIKI_CATEGORIES.map(name => [`wiki.category.${name}`, `category/${name}`] as [string, string]),
        ...roles.map(role => [`role.${role}.name`, `role/${role}`] as [string, string]),
        ...MODIFIERS.map(name => [`wiki.article.modifier.${name}.title`, `modifier/${name}`] as [string, string]),
        ...STANDARD_ARTICLES.map(name => [`wiki.article.standard.${name}.title`, `standard/${name}`] as [string, string]),
        ...GENERATED_ARTICLES.map(name => [`wiki.article.generated.${name}.title`, `generated/${name}`] as [string, string]),
    ];
    for (const [key, link] of articles) {
        for (const [langKey] of textsOf(key)) sources.push({ langKey, link });
    }
    for (const [key, value] of Object.entries(keywords)) {
        const links = new Set((Array.isArray(value) ? value : [value]).map(datum => datum.link));
        for (const [langKey] of textsOf(key)) {
            for (const link of links) sources.push({ langKey, link });
        }
    }
    return sources;
}

// Texts deliberately shared by keywords that link to different places.
const ALLOWED_SHARED_TEXTS: string[] = [];

for (const file of [LANG_FILE, KEYWORDS_FILE]) {
    test(`${file} has no duplicate keys`, () => {
        // JSON.parse silently keeps the last duplicate, hiding the earlier definition.
        const duplicates = [...topLevelKeyLines(file)]
            .filter(([, lines]) => lines.length > 1)
            .map(([key, lines]) => `${key} (lines ${lines.join(', ')})`);
        assert.deepEqual(duplicates, []);
    });
}

test('variant lists are numbered from 0 with no gaps', () => {
    const broken: string[] = [];
    for (const [key, indices] of variantGroups()) {
        indices.sort((a, b) => a - b);
        if (indices.some((value, i) => value !== i)) broken.push(`${key}: var.${indices.join(', var.')}`);
    }
    assert.deepEqual(broken, []);
});

test('variants have a base key', () => {
    const orphans = [...variantGroups().keys()].filter(key => !(key in lang));
    assert.deepEqual(orphans, []);
});

test('variants do not repeat their base text or each other', () => {
    const repeats: string[] = [];
    for (const key of variantGroups().keys()) {
        const seen = new Map<string, string>();
        for (const [langKey, text] of textsOf(key)) {
            const lower = text.toLowerCase();
            if (seen.has(lower)) repeats.push(`${langKey} repeats ${seen.get(lower)} ("${text}")`);
            else seen.set(lower, langKey);
        }
    }
    assert.deepEqual(repeats, []);
});

test('every keyword has text in en_us.json', () => {
    const missing = Object.keys(keywords).filter(key => !(key in lang));
    assert.deepEqual(missing, []);
});

test('every keyword link points to an existing wiki article', () => {
    const dead: string[] = [];
    for (const [key, value] of Object.entries(keywords)) {
        for (const datum of Array.isArray(value) ? value : [value]) {
            if (datum.link !== undefined && !linkTargetExists(datum.link)) dead.push(`${key} -> ${datum.link}`);
        }
    }
    assert.deepEqual(dead, []);
});

test('keywords that share a text link to the same place', () => {
    // Matching ignores case, so "Town" and "town" are the same text.
    const byText = new Map<string, { langKey: string, link: string | undefined }[]>();
    for (const source of keywordSources()) {
        const text = lang[source.langKey].toLowerCase();
        if (!byText.has(text)) byText.set(text, []);
        byText.get(text)!.push(source);
    }
    const conflicts: string[] = [];
    for (const [text, sources] of byText) {
        if (new Set(sources.map(source => source.link)).size <= 1) continue;
        if (ALLOWED_SHARED_TEXTS.includes(text)) continue;
        const described = [...new Set(sources.map(source => `${source.langKey} -> ${source.link ?? 'no link'}`))];
        conflicts.push(`"${text}": ${described.join(', ')}`);
    }
    assert.deepEqual(conflicts, []);
});

test('the lists read from source are not empty', () => {
    assert.ok(WIKI_CATEGORIES.length > 0);
    assert.ok(GENERATED_ARTICLES.length > 0);
    assert.ok(MODIFIERS.length > 0);
    assert.ok(roles.length > 0);
});
