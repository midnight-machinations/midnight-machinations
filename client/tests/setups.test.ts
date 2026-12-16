// A game mode has setups labeled A, B, C... Their outlines are labeled like "B3",
// and a game picks a setup with probability proportional to its weight.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { outlineLabel, setupChance, setupLetter } from '../src/game/setupLabels.ts';
import { dataToSetup } from '../src/components/gameModeSettings/gameMode/migrations/multipleSetups.ts';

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
    assert.deepEqual(dataToSetup(data), { weight: 1, ...data });
});
