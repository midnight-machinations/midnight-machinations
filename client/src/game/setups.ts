import { Setup } from "../components/gameModeSettings/gameMode";
import { defaultPhaseTimes } from "./gameState";
import { ModifierID } from "./modifiers";
import { RoleList, RoleOutline, translateRoleOutline } from "./roleListState.d";
import { UnsafeString } from "./gameState.d";
import { Role } from "./roleState.d";

export type { Setup };

export function setupLetter(setupIndex: number): string {
    let letters = "";
    let n = setupIndex + 1;
    while (n > 0) {
        const remainder = (n - 1) % 26;
        letters = String.fromCharCode(65 + remainder) + letters;
        n = Math.floor((n - 1) / 26);
    }
    return letters;
}

export function outlineLabel(setupCount: number, setupIndex: number, outlineIndex: number): string {
    return (setupCount > 1 ? setupLetter(setupIndex) : "") + (outlineIndex + 1);
}

export function setupChance(setups: readonly { weight: number }[], index: number): number {
    const total = setups.reduce((sum, setup) => sum + Math.max(0, setup.weight), 0);
    if (total === 0) return 1 / setups.length;
    return Math.max(0, setups[index].weight) / total;
}

export function defaultSetup(): Setup {
    return {
        weight: 1,
        roleList: [],
        phaseTimes: defaultPhaseTimes(),
        enabledRoles: [],
        modifierSettings: []
    };
}

export function newSetupCopyingLast(setups: Setup[]): Setup {
    const last = setups[setups.length - 1];
    return last === undefined ? defaultSetup() : { ...structuredClone(last), weight: 1 };
}

export function openTabsAfterRemovingSetup(openTabs: number[], removedSetup: number): number[] {
    return openTabs
        .filter(index => index !== removedSetup)
        .map(index => index > removedSetup ? index - 1 : index);
}

export function roleListsInSetup(setups: Setup[]): RoleList[] {
    return setups.map(setup => setup.roleList);
}

export function highestOutlineCountOfRoleLists(roleLists: RoleList[]): number {
    return Math.max(0, ...roleLists.map(roleList => roleList.length));
}

export function setupOutlineCount(setups: Setup[]): number {
    return highestOutlineCountOfRoleLists(roleListsInSetup(setups));
}

export function rolesEnabledInAnySetup(setups: Setup[]): Role[] {
    const roles = new Set<Role>();
    for (const setup of setups) {
        for (const role of setup.enabledRoles) roles.add(role);
    }
    return [...roles];
}

export function modifiersEnabledInAnySetup(setups: Setup[]): ModifierID[] {
    const modifiers = new Set<ModifierID>();
    for (const setup of setups) {
        for (const [modifier] of setup.modifierSettings) modifiers.add(modifier);
    }
    return [...modifiers];
}

export function resizedByRoleListSetups(setups: Setup[], outlineCount: number): Setup[] {
    return setups.map(setup => {
        const roleList: RoleOutline[] = setup.roleList.slice(0, outlineCount);
        while (roleList.length < outlineCount) roleList.push([{ roleSet: "any" }]);
        return { ...setup, roleList };
    });
}

export function isModifierEnabledInEverySetup(setups: Setup[], modifier: ModifierID): boolean {
    return setups.length > 0 && setups.every(setup => setup.modifierSettings.some(([id]) => id === modifier));
}

export function translateOutlineIndex(roleLists: RoleList[], outlineIndex: number, playerNames: UnsafeString[], separator: string = " "): string {
    return roleLists
        .map((roleList, setupIndex) => {
            const outline = roleList[outlineIndex];
            if (outline === undefined) return null;
            return `${outlineLabel(roleLists.length, setupIndex, outlineIndex)}: ${translateRoleOutline(outline, playerNames)}`;
        })
        .filter(text => text !== null)
        .join(separator);
}
