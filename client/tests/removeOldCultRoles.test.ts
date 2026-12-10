// The cult rework removed Disciple, Zealot and the cult insider group. Saved and shared game modes
// that name them are migrated so the server can still read them.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
    removeOldCultRolesFromEnabledRoles,
    removeOldCultRolesFromRoleList,
} from '../src/components/gameModeSettings/gameMode/migrations/removeOldCultRoles.ts';

test('removed roles are dropped from enabled roles', () => {
    assert.deepEqual(
        removeOldCultRolesFromEnabledRoles(["apostle", "disciple", "zealot", "detective"]),
        ["apostle", "detective"]
    );
});

test('removed role options become the cult role set and keep their other fields', () => {
    assert.deepEqual(
        removeOldCultRolesFromRoleList([
            [{ role: "zealot", winIfAny: ["cult"], playerPool: [1] }],
            [{ role: "disciple" }, { role: "detective" }],
        ]),
        [
            [{ roleSet: "cult", winIfAny: ["cult"], playerPool: [1] }],
            [{ roleSet: "cult" }, { role: "detective" }],
        ]
    );
});

test('an outline with both removed roles gets one cult option', () => {
    assert.deepEqual(
        removeOldCultRolesFromRoleList([[{ role: "disciple" }, { role: "zealot" }]]),
        [[{ roleSet: "cult" }]]
    );
});

test('the cult insider group is removed from options', () => {
    assert.deepEqual(
        removeOldCultRolesFromRoleList([
            [{ role: "apostle", insiderGroups: ["cult"] }],
            [{ roleSet: "town", insiderGroups: ["cult", "mafia"] }],
        ]),
        [
            [{ role: "apostle", insiderGroups: [] }],
            [{ roleSet: "town", insiderGroups: ["mafia"] }],
        ]
    );
});

test('data that is already valid, or not a list, is left alone', () => {
    const roleList = [[{ role: "apostle" }], [{ roleSet: "cult", winIfAny: ["cult"] }]];
    assert.deepEqual(removeOldCultRolesFromRoleList(roleList), roleList);
    assert.equal(removeOldCultRolesFromRoleList(undefined), undefined);
    assert.equal(removeOldCultRolesFromEnabledRoles(null), null);
});
