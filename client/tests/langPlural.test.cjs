const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const ts = require('typescript');

const langDir = path.join(__dirname, '../src/resources/lang');
const langJson = file => JSON.parse(fs.readFileSync(path.join(langDir, file), 'utf8'));
const lang = {};
vm.runInNewContext(ts.transpileModule(fs.readFileSync(path.join(__dirname, '../src/game/lang.tsx'), 'utf8'), {
    compilerOptions: { module: ts.ModuleKind.CommonJS },
}).outputText, {
    exports: lang,
    Intl,
    console,
    require: name => {
        const file = name.match(/lang\/(\w+)\.json$/);
        if (file) return { default: langJson(`${file[1]}.json`) };
        throw new Error(name);
    },
});
const format = (text, values, locale = 'en-US') => lang.formatLangString(text, values, new Intl.PluralRules(locale));

test('placeholders are replaced, including repeats, and missing values are left alone', () => {
    assert.equal(format('\\0 is whispering to \\1.', ['Alice', 'Bob']), 'Alice is whispering to Bob.');
    assert.equal(format('\\0 and \\0 again, \\2', ['x']), 'x and x again, \\2');
});

test('a value containing a placeholder is not substituted again', () => {
    assert.equal(format('\\0 whispers to \\1', ['\\1', 'Bob']), '\\1 whispers to Bob');
});

test('English plural forms', () => {
    const text = '\\0 {\\0|one:**bullet**|other:**bullets**} remaining';
    assert.equal(format(text, [1]), '1 **bullet** remaining');
    assert.equal(format(text, [2]), '2 **bullets** remaining');
    assert.equal(format(text, [0]), '0 **bullets** remaining');
    assert.equal(format(text, ['1']), '1 **bullet** remaining');
});

test('exact matches win over categories, and forms can contain placeholders', () => {
    const text = '{\\0|=0:No bullets|one:\\0 bullet|other:\\0 bullets} for \\1';
    assert.equal(format(text, [0, 'Alice']), 'No bullets for Alice');
    assert.equal(format(text, [1, 'Alice']), '1 bullet for Alice');
    assert.equal(format(text, [5, 'Alice']), '5 bullets for Alice');
});

test('a missing or non-numeric value uses the other form', () => {
    const text = '{\\0|one:bullet|other:bullets}';
    assert.equal(format(text, []), 'bullets');
    assert.equal(format(text, ['lots']), 'bullets');
});

test('other languages use their own plural rules', () => {
    const polish = '\\0 {\\0|one:kula|few:kule|many:kul|other:kuli}';
    assert.equal(format(polish, [1], 'pl'), '1 kula');
    assert.equal(format(polish, [3], 'pl'), '3 kule');
    assert.equal(format(polish, [5], 'pl'), '5 kul');
    assert.equal(format(polish, [22], 'pl'), '22 kule');
    const arabic = '{\\0|zero:z|one:o|two:t|few:f|many:m|other:x}';
    assert.deepEqual([0, 1, 2, 3, 11, 100].map(n => format(arabic, [n], 'ar')), ['z', 'o', 't', 'f', 'm', 'x']);
});

test('a malformed block is left as written', () => {
    assert.equal(format('{\\0|bullet|bullets}', [1]), '{1|bullet|bullets}');
});

test('every plural block in every lang file has an other form', () => {
    for (const file of fs.readdirSync(langDir)) {
        for (const [key, value] of Object.entries(langJson(file))) {
            for (const [block] of value.matchAll(/\{\\\d+((?:\|[^|{}]*)+)\}/g)) {
                assert.match(block, /\|other:/, `${file} ${key}: ${block}`);
            }
        }
    }
});

test('translate uses the current language', () => {
    assert.equal(lang.default('role.vigilante.roleDataText', 1), '1 bullet remaining');
    assert.equal(lang.default('role.vigilante.roleDataText', 3), '3 bullets remaining');
});
