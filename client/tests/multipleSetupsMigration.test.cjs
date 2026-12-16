// Runs saved and shared game modes from before setups existed through the registered migrations:
// each becomes a game mode with one setup, holding what the game mode held before.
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
    }).outputText, { exports, require: requireMock, console: { log() {} } });
    return exports;
}

const parse = load('parse.ts', name => { throw new Error(name); });
const registry = load('migrations/registry.ts', name => { if (name === '../parse') return parse; throw new Error(name); });
const migrationDeps = name => {
    if (name === './registry') return registry;
    if (name === '../parse') return parse;
    if (name === '../../../../game/gameState') return { defaultPhaseTimes: () => ({}) };
    if (name === './removeNaughtyList') return load('migrations/removeNaughtyList.ts', migrationDeps);
    if (name === './removeOldCultRoles') return load('migrations/removeOldCultRoles.ts', migrationDeps);
    if (name === './multipleSetups') return load('migrations/multipleSetups.ts', migrationDeps);
    throw new Error(name);
};
const migrations = load('migrations/index.ts', name => {
    if (name === '../parse') return parse;
    if (name === './registry') return registry;
    if (name === './gameModeStorageMigrations') return load('migrations/gameModeStorageMigrations.ts', migrationDeps);
    if (name === './shareableGameModeMigrations') return load('migrations/shareableGameModeMigrations.ts', migrationDeps);
    if (name.startsWith('./')) return {};
    throw new Error(name);
});
const parseFromJson = migrations.default;
// The migrations run in their own vm context, so compare plain copies.
const plain = value => JSON.parse(JSON.stringify(value));

const BEFORE = '2026-12-09-remove-old-cult-roles';
const data = () => ({
    roleList: [[{ role: 'detective' }], [{ roleSet: 'mafia' }]],
    phaseTimes: { night: 60 },
    enabledRoles: ['detective', 'godfather'],
    modifierSettings: [],
});

test('each player count of a saved game mode gets one setup', () => {
    const result = parseFromJson('GameModeStorage', {
        format: BEFORE,
        gameModes: [{ name: 'Old', data: { '7': data(), '8': data() } }],
    });
    assert.equal(result.type, 'success');
    assert.equal(result.value.format, migrations.getLatestFormat('GameModeStorage'));
    for (const players of ['7', '8']) {
        assert.deepEqual(plain(result.value.gameModes[0].data[players]), { setups: [{ weight: 1, ...data() }] });
    }
});

test('a shared game mode gets one setup and keeps its name', () => {
    const result = parseFromJson('ShareableGameMode', { format: BEFORE, name: 'Old', ...data() });
    assert.equal(result.type, 'success');
    assert.equal(result.value.format, migrations.getLatestFormat('ShareableGameMode'));
    assert.deepEqual(plain(result.value), {
        format: migrations.getLatestFormat('ShareableGameMode'),
        name: 'Old',
        setups: [{ weight: 1, ...data() }],
    });
});

test('the default game modes load as game modes with one setup each', () => {
    const defaults = JSON.parse(fs.readFileSync(path.join(__dirname, '../src/resources/defaultGameModes.json'), 'utf8'));
    const result = parseFromJson('GameModeStorage', defaults);
    assert.equal(result.type, 'success');
    for (const gameMode of result.value.gameModes) {
        for (const players of Object.keys(gameMode.data)) {
            const { setups } = gameMode.data[players];
            assert.equal(setups.length, 1);
            assert.equal(setups[0].weight, 1);
            assert.equal(setups[0].roleList.length, Number(players));
        }
    }
});
