// Runs saved and shared game modes from before the cult rework through the registered migrations,
// so a wrong `matches` predicate or format chain fails here, not only in the helper functions.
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

const BEFORE = '2026-12-03-remove-naughty-list';
const data = () => ({
    roleList: [[{ role: 'zealot', insiderGroups: ['cult', 'mafia'] }], [{ role: 'disciple' }, { role: 'detective' }]],
    enabledRoles: ['apostle', 'disciple', 'zealot', 'detective'],
});
const migrated = {
    roleList: [[{ roleSet: 'cult', insiderGroups: ['mafia'] }], [{ roleSet: 'cult' }, { role: 'detective' }]],
    enabledRoles: ['apostle', 'detective'],
};

test('a saved game mode loses the removed cult roles', () => {
    const result = parseFromJson('GameModeStorage', {
        format: BEFORE,
        gameModes: [{ name: 'Old', data: { '7': data(), '8': data() } }],
    });
    assert.equal(result.type, 'success');
    assert.equal(result.value.format, migrations.getLatestFormat('GameModeStorage'));
    for (const players of ['7', '8']) {
        const [setup] = result.value.gameModes[0].data[players].setups;
        assert.deepEqual(plain(setup.roleList), migrated.roleList);
        assert.deepEqual(plain(setup.enabledRoles), migrated.enabledRoles);
    }
});

test('a shared game mode loses the removed cult roles', () => {
    const result = parseFromJson('ShareableGameMode', { format: BEFORE, name: 'Old', ...data() });
    assert.equal(result.type, 'success');
    assert.equal(result.value.format, migrations.getLatestFormat('ShareableGameMode'));
    const [setup] = result.value.setups;
    assert.deepEqual(plain(setup.roleList), migrated.roleList);
    assert.deepEqual(plain(setup.enabledRoles), migrated.enabledRoles);
});
