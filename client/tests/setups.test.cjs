const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const ts = require('typescript');

function load(file, requireMock) {
    const exports = {};
    vm.runInNewContext(ts.transpileModule(fs.readFileSync(path.join(__dirname, '../src', file), 'utf8'), {
        compilerOptions: { module: ts.ModuleKind.CommonJS },
    }).outputText, { exports, require: requireMock });
    return exports;
}

const { openTabsAfterRemovingSetup, outlineLabel, setupChance, setupLetter, translateOutlineIndex } = load('game/setups.ts', name => {
    if (name === './gameState') return { defaultPhaseTimes: () => ({}) };
    if (name === './roleListState.d') return { translateRoleOutline: outline => outline[0].role };
    throw new Error(name);
});
const { gameModeSettingsBeforeSetupsToOnlySetup } = load('components/gameModeSettings/gameMode/migrations/multipleSetups.ts', name => { throw new Error(name); });

test('setups are lettered A to Z, then AA onwards', () => {
    assert.equal(setupLetter(0), 'A');
    assert.equal(setupLetter(1), 'B');
    assert.equal(setupLetter(25), 'Z');
    assert.equal(setupLetter(26), 'AA');
    assert.equal(setupLetter(27), 'AB');
    assert.equal(setupLetter(51), 'AZ');
    assert.equal(setupLetter(52), 'BA');
    assert.equal(setupLetter(701), 'ZZ');
    assert.equal(setupLetter(702), 'AAA');
});

test('outlines are labeled by setup letter, unless there is only one setup', () => {
    assert.equal(outlineLabel(1, 0, 0), '1');
    assert.equal(outlineLabel(1, 0, 11), '12');
    assert.equal(outlineLabel(2, 0, 0), 'A1');
    assert.equal(outlineLabel(2, 1, 11), 'B12');
});

test('an outline index is translated in every setup', () => {
    const roleLists = [[[{ role: 'detective' }]], [[{ role: 'doctor' }]]];
    assert.equal(translateOutlineIndex(roleLists, 0, []), 'A1: detective B1: doctor');
    assert.equal(translateOutlineIndex([roleLists[0]], 0, []), '1: detective');
});

test('a setup is picked in proportion to its weight', () => {
    const setups = [{ weight: 10 }, { weight: 40 }, { weight: 0 }];
    assert.equal(setupChance(setups, 0), 0.2);
    assert.equal(setupChance(setups, 1), 0.8);
    assert.equal(setupChance(setups, 2), 0);
});

test('if every weight is zero, every setup is equally likely', () => {
    const setups = [{ weight: 0 }, { weight: 0 }];
    assert.equal(setupChance(setups, 0), 0.5);
    assert.equal(setupChance(setups, 1), 0.5);
});

test('old game mode data becomes a setup with weight 1', () => {
    const data = {
        roleList: [[{ role: 'detective' }]],
        phaseTimes: { night: 60 },
        enabledRoles: ['detective'],
        modifierSettings: [['deadCanChat', { type: 'deadCanChat' }]],
    };
    assert.deepEqual(JSON.parse(JSON.stringify(gameModeSettingsBeforeSetupsToOnlySetup(data))), { weight: 1, ...data });
});

test('removing a setup keeps the other open tabs on the same setups', () => {
    // A and C open, A removed: C is now at index 1
    assert.deepEqual(openTabsAfterRemovingSetup([0, 2], 0), [1]);
    // B and C open, B removed: C is now at index 1
    assert.deepEqual(openTabsAfterRemovingSetup([1, 2], 1), [1]);
    // A open, C removed: A stays
    assert.deepEqual(openTabsAfterRemovingSetup([0], 2), [0]);
    assert.deepEqual(openTabsAfterRemovingSetup([1], 1), []);
});
