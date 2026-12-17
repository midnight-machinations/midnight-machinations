import { Setup } from "../components/gameModeSettings/gameMode";
import { ListMapData } from "../ListMap";
import { defaultPhaseTimes } from "./gameState";
import { ModifierID, ModifierState } from "./modifiers";
import { RoleList, RoleOutline, translateRoleOutline } from "./roleListState.d";
import { UnsafeString } from "./gameState.d";
import { Role } from "./roleState.d";

export type { Setup };
export { outlineLabel, setupChance, setupLetter } from "./setupLabels";
import { outlineLabel } from "./setupLabels";

export type SetupPacketData = Omit<Setup, "modifierSettings"> & {
    modifierSettings: { modifiers: ListMapData<ModifierID, ModifierState> }
};

export function setupFromPacket(setup: SetupPacketData): Setup {
    return { ...setup, modifierSettings: setup.modifierSettings.modifiers };
}

export function setupToPacket(setup: Setup): SetupPacketData {
    return { ...setup, modifierSettings: { modifiers: setup.modifierSettings } };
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

export function roleLists(setups: Setup[]): RoleList[] {
    return setups.map(setup => setup.roleList);
}

export function outlineCount(setups: Setup[]): number {
    return setups[0]?.roleList.length ?? 0;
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

export function withRoleListLength(setups: Setup[], outlineCount: number): Setup[] {
    return setups.map(setup => {
        const roleList: RoleOutline[] = setup.roleList.slice(0, outlineCount);
        while (roleList.length < outlineCount) roleList.push([{ roleSet: "any" }]);
        return { ...setup, roleList };
    });
}

export function modifierInEverySetup(setups: Setup[], modifier: ModifierID): boolean {
    return setups.length > 0 && setups.every(setup => setup.modifierSettings.some(([id]) => id === modifier));
}

export function translateOutlineSlot(roleLists: RoleList[], outlineIndex: number, playerNames: UnsafeString[]): string {
    return roleLists
        .map((roleList, setupIndex) => {
            const outline = roleList[outlineIndex];
            if (outline === undefined) return null;
            return `${outlineLabel(roleLists.length, setupIndex, outlineIndex)}: ${translateRoleOutline(outline, playerNames)}`;
        })
        .filter(text => text !== null)
        .join(" ");
}
