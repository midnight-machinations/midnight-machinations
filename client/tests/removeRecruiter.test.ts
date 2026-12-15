// The Recruiter role was removed. Saved and shared game modes that name it are migrated so the
// server can still read them.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
    removeRecruiterFromEnabledRoles,
    removeRecruiterFromRoleList,
} from '../src/components/gameModeSettings/gameMode/migrations/removeRecruiter.ts';

test('the recruiter is dropped from enabled roles', () => {
    assert.deepEqual(
        removeRecruiterFromEnabledRoles(["mafioso", "recruiter", "detective"]),
        ["mafioso", "detective"]
    );
});

test('recruiter options become the mafiaKilling role set and keep their other fields', () => {
    assert.deepEqual(
        removeRecruiterFromRoleList([
            [{ role: "recruiter", insiderGroups: ["mafia"], playerPool: [1] }],
            [{ role: "recruiter" }, { role: "detective" }],
        ]),
        [
            [{ roleSet: "mafiaKilling", insiderGroups: ["mafia"], playerPool: [1] }],
            [{ roleSet: "mafiaKilling" }, { role: "detective" }],
        ]
    );
});

test('an outline that already had a mafiaKilling option gets only one', () => {
    assert.deepEqual(
        removeRecruiterFromRoleList([[{ roleSet: "mafiaKilling" }, { role: "recruiter" }]]),
        [[{ roleSet: "mafiaKilling" }]]
    );
});

test('data that is already valid, or not a list, is left alone', () => {
    const roleList = [[{ role: "mafioso" }], [{ roleSet: "mafiaKilling" }], "garbage"];
    assert.deepEqual(removeRecruiterFromRoleList(roleList), roleList);
    assert.equal(removeRecruiterFromRoleList(undefined), undefined);
    assert.equal(removeRecruiterFromEnabledRoles(null), null);
});
