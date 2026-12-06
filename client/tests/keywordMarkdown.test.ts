// Wiki text is rendered with marked before keywords are matched, and marked
// HTML-escapes characters such as apostrophes. Checks that keywordTextForms
// registers a form of each keyword that still matches after that escaping.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import { marked } from 'marked';
import { keywordTextForms } from '../src/components/keywordTextForms.ts';

const read = (file: string) => fs.readFileSync(new URL(`../src/${file}`, import.meta.url), 'utf8');
const lang: Record<string, string> = JSON.parse(read('resources/lang/en_us.json'));
const keywords: Record<string, unknown> = JSON.parse(read('resources/keywords.json'));

// Same options StyledText passes to marked.
const renderMarkdown = (text: string) => marked.parse(text, { breaks: true, mangle: false, headerIds: false, gfm: true });

function keywordTexts(): string[] {
    const texts: string[] = [];
    for (const key of Object.keys(keywords)) {
        if (lang[key] !== undefined) texts.push(lang[key]);
        for (let i = 0; lang[`${key}:var.${i}`] !== undefined; i++) texts.push(lang[`${key}:var.${i}`]);
    }
    return texts;
}

test('keywords with HTML-escaped characters still match in markdown', () => {
    const samples = [...new Set([...keywordTexts().filter(text => /[&<>"']/.test(text)), "can't tell", 'Tom & Jerry'])];
    const unmatched = samples.filter(text => {
        const html = renderMarkdown(`Before ${text} after.`);
        return !keywordTextForms(text).some(form => html.includes(form));
    });
    assert.deepEqual(unmatched, []);
});

test('the raw text is always one of the forms, for plain-text chat', () => {
    assert.deepEqual(keywordTextForms('Mafia'), ['Mafia']);
    assert.ok(keywordTextForms("can't tell").includes("can't tell"));
});
