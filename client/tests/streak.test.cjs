// Weeks are local calendar weeks, so run in a zone with daylight saving time.
process.env.TZ = 'America/New_York';

const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const ts = require('typescript');

const streakModule = {};
vm.runInNewContext(ts.transpileModule(fs.readFileSync(path.join(__dirname, '../src/menu/lobby/streak.ts'), 'utf8'), {
    compilerOptions: { module: ts.ModuleKind.CommonJS },
}).outputText, { exports: streakModule, Date, Math });
const { getStreakProgress } = streakModule;

const streak = (lastPlayed, length) => ({ format: 'current', lastPlayed, length });
const at = isoLocal => new Date(isoLocal).getTime();

test('first game starts a one week streak', () => {
    const progress = getStreakProgress(streak(null, 0), at('2026-06-10T12:00'));
    assert.deepEqual({ ...progress }, { length: 1, advanced: true, lastPlayed: at('2026-06-10T12:00'), justDied: false });
});

test('playing again in the same week keeps the streak', () => {
    const progress = getStreakProgress(streak(at('2026-06-07T09:00'), 3), at('2026-06-13T23:00'));
    assert.equal(progress.length, 3);
    assert.equal(progress.advanced, false);
    assert.equal(progress.justDied, false);
});

test('playing the next week advances the streak', () => {
    const progress = getStreakProgress(streak(at('2026-06-13T23:00'), 3), at('2026-06-14T00:30'));
    assert.equal(progress.length, 4);
    assert.equal(progress.advanced, true);
    assert.equal(progress.justDied, false);
});

test('skipping a week ends the streak', () => {
    const progress = getStreakProgress(streak(at('2026-06-01T12:00'), 7), at('2026-06-17T12:00'));
    assert.equal(progress.length, 1);
    assert.equal(progress.justDied, true);
});

// DST starts Sunday 2026-03-08 and ends Sunday 2026-11-01 in New York, so the weeks
// around those dates are 167 and 169 hours long.
for (const [name, lastPlayed, now] of [
    ['into the week DST starts', '2026-03-04T12:00', '2026-03-10T12:00'],
    ['out of the week DST starts', '2026-03-10T12:00', '2026-03-17T12:00'],
    ['into the week DST ends', '2026-10-28T12:00', '2026-11-03T12:00'],
    ['out of the week DST ends', '2026-11-03T12:00', '2026-11-10T12:00'],
]) {
    test(`a consecutive week ${name} advances the streak`, () => {
        const progress = getStreakProgress(streak(at(lastPlayed), 5), at(now));
        assert.equal(progress.justDied, false);
        assert.equal(progress.length, 6);
    });
}
