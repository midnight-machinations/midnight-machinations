const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const ts = require('typescript');

const dir = path.join(__dirname, '../src/components/gameModeSettings/gameMode');
function load(file, requireMock) {
    const exports = {};
    vm.runInNewContext(ts.transpileModule(fs.readFileSync(path.join(dir, file), 'utf8'), {
        compilerOptions: { module: ts.ModuleKind.CommonJS },
    }).outputText, { exports, require: requireMock, console });
    return exports;
}

const parse = load('parse.ts', name => { throw new Error(name); });
const registry = load('migrations/registry.ts', name => { if (name === '../parse') return parse; throw new Error(name); });
const migrations = load('migrations/index.ts', name => {
    if (name === '../parse') return parse;
    if (name === './registry') return registry;
    if (name === './streakMigrations') return load('migrations/streakMigrations.ts', n => {
        if (n === './registry') return registry;
        if (n === '../parse') return parse;
        throw new Error(n);
    });
    // The other data types' migrations aren't needed here.
    if (name.startsWith('./')) return {};
    throw new Error(name);
});
const parseFromJson = migrations.default;

test('a new streak migrates from the initial format', () => {
    const result = parseFromJson('Streak', { format: 'initial', lastPlayed: null, length: 0 });
    assert.equal(result.type, 'success');
    assert.equal(result.value.length, 0);
    assert.equal(result.value.lastPlayed, null);
});

test('unparseable stored data (loaded as null) is a failure, not a crash', () => {
    assert.equal(parseFromJson('Streak', null).type, 'failure');
});
