// Wiki text is rendered with marked before keywords are matched, and marked
// HTML-escapes characters such as apostrophes. Checks that keywordTextForms
// registers a form of each keyword that still matches after that escaping.
const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const ts = require('typescript');
const { marked } = require('marked');

const read = file => fs.readFileSync(path.join(__dirname, '../src', file), 'utf8');
const lang = JSON.parse(read('resources/lang/en_us.json'));
const keywords = JSON.parse(read('resources/keywords.json'));

const forms = {};
vm.runInNewContext(ts.transpileModule(read('components/keywordTextForms.ts'), {
    compilerOptions: { module: ts.ModuleKind.CommonJS },
}).outputText, { exports: forms });

// Same options StyledText passes to marked.
const renderMarkdown = text => marked.parse(text, { breaks: true, mangle: false, headerIds: false, gfm: true });

function keywordTexts() {
    const texts = [];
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
        return !forms.keywordTextForms(text).some(form => html.includes(form));
    });
    assert.deepEqual(unmatched, []);
});

test('the raw text is always one of the forms, for plain-text chat', () => {
    assert.deepEqual([...forms.keywordTextForms('Mafia')], ['Mafia']);
    assert.ok(forms.keywordTextForms("can't tell").includes("can't tell"));
});
