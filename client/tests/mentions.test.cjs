const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const ts = require('typescript');

function load(file, requireMock, globals = {}) {
    const exports = {};
    vm.runInNewContext(ts.transpileModule(fs.readFileSync(path.join(__dirname, '../src', file), 'utf8'), {
        compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022 },
    }).outputText, { exports, require: requireMock, ...globals });
    return exports;
}

const roleListState = { translateRoleOutline: outline => outline[0].role };
const setups = load('game/setups.ts', name => {
    if (name === './gameState') return { defaultPhaseTimes: () => ({}) };
    if (name === './roleListState.d') return roleListState;
    throw new Error(name);
});
const { replaceMentions } = load('game/mentions.ts', name => {
    if (name === './gameState.d') return {};
    if (name === './roleListState.d') return roleListState;
    if (name === './setups') return setups;
    throw new Error(name);
}, { navigator: { userAgent: 'node' } });

const outlines = (...roles) => roles.map(role => [{ role }]);
const twelve = (prefix) => outlines(...Array.from({ length: 12 }, (_, i) => `${prefix}${i + 1}`));

test('with one setup, outline mentions keep plain numbers', () => {
    assert.equal(replaceMentions('@o1 and @o12', [], [twelve('a')]), '1: a1 and 12: a12');
});

test('@o followed by a setup letter mentions only that setup\'s outline', () => {
    const roleLists = [twelve('a'), twelve('b')];
    assert.equal(replaceMentions('@oA1', [], roleLists), 'A1: a1');
    assert.equal(replaceMentions('@oB12 @oB1', [], roleLists), 'B12: b12 B1: b1');
});

test('@o followed by just a number mentions that outline in every setup', () => {
    const roleLists = [twelve('a'), twelve('b')];
    assert.equal(replaceMentions('@o1', [], roleLists), 'A1: a1 B1: b1');
    assert.equal(replaceMentions('@o12', [], roleLists), 'A12: a12 B12: b12');
});

test('mentions of setups or outlines that don\'t exist are left alone', () => {
    const roleLists = [outlines('a1'), outlines('b1')];
    assert.equal(replaceMentions('@oC1 @o2', [], roleLists), '@oC1 @o2');
});

test('player mentions are replaced alongside outline mentions', () => {
    assert.equal(replaceMentions('@2 is @o1', ['Ann', 'Bob'], [outlines('a1')]), 'Bob is 1: a1');
});
