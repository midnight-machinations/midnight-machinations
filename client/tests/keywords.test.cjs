// Checks that keywords.json and en_us.json agree, so every keyword links to a real
// article and every variant is reachable. StyledText looks variants up as
// `${key}:var.0`, `${key}:var.1`, ... and stops at the first missing index.
const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const src = file => path.join(__dirname, '../src', file);
const readRaw = file => fs.readFileSync(src(file), 'utf8');

const LANG_FILE = 'resources/lang/en_us.json';
const KEYWORDS_FILE = 'resources/keywords.json';
const lang = JSON.parse(readRaw(LANG_FILE));
const keywords = JSON.parse(readRaw(KEYWORDS_FILE));

const VARIANT = /^(.*):var\.(\d+)$/;

function variantGroups() {
    const groups = new Map();
    for (const key of Object.keys(lang)) {
        const match = VARIANT.exec(key);
        if (!match) continue;
        if (!groups.has(match[1])) groups.set(match[1], []);
        groups.get(match[1]).push(Number(match[2]));
    }
    return groups;
}

// Both files keep one top-level entry per line, so the first key on a line is a top-level key.
function topLevelKeyLines(file) {
    const lines = new Map();
    readRaw(file).split('\n').forEach((line, index) => {
        const match = /^\s*"((?:[^"\\]|\\.)*)"\s*:/.exec(line);
        if (!match) return;
        if (!lines.has(match[1])) lines.set(match[1], []);
        lines.get(match[1]).push(index + 1);
    });
    return lines;
}

function constArray(file, name) {
    const match = new RegExp(`${name}\\s*=\\s*\\[([^\\]]*)\\]`).exec(readRaw(file));
    assert.ok(match, `could not find ${name} in ${file}`);
    return [...match[1].matchAll(/"([^"]+)"/g)].map(m => m[1]);
}

const WIKI_CATEGORIES = constArray('components/Wiki.tsx', 'WIKI_CATEGORIES');
const GENERATED_ARTICLES = constArray('components/WikiArticleLink.tsx', 'GENERATED_ARTICLES');

function linkTargetExists(link) {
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
    const broken = [];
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
    const repeats = [];
    for (const [key, indices] of variantGroups()) {
        const seen = new Map([[String(lang[key]).toLowerCase(), key]]);
        for (const i of indices.sort((a, b) => a - b)) {
            const variantKey = `${key}:var.${i}`;
            const text = String(lang[variantKey]).toLowerCase();
            if (seen.has(text)) repeats.push(`${variantKey} repeats ${seen.get(text)} ("${lang[variantKey]}")`);
            else seen.set(text, variantKey);
        }
    }
    assert.deepEqual(repeats, []);
});

test('every keyword has text in en_us.json', () => {
    const missing = Object.keys(keywords).filter(key => !(key in lang));
    assert.deepEqual(missing, []);
});

test('every keyword link points to an existing wiki article', () => {
    const dead = [];
    for (const [key, value] of Object.entries(keywords)) {
        for (const data of Array.isArray(value) ? value : [value]) {
            if (data.link !== undefined && !linkTargetExists(data.link)) dead.push(`${key} -> ${data.link}`);
        }
    }
    assert.deepEqual(dead, []);
});

test('the article lists read from source are not empty', () => {
    assert.ok(WIKI_CATEGORIES.length > 0);
    assert.ok(GENERATED_ARTICLES.length > 0);
});
