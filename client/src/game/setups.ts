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

/** A setup as the server sends and receives it. */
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

/** A new setup to add after the others: a copy of the last setup, with weight 1. */
export function newSetupAfter(setups: Setup[]): Setup {
    const last = setups[setups.length - 1];
    return last === undefined ? defaultSetup() : { ...structuredClone(last), weight: 1 };
}

/** Every setup's role list, in setup order. */
export function roleLists(setups: Setup[]): RoleList[] {
    return setups.map(setup => setup.roleList);
}

/** The number of outlines in every setup's role list. */
export function outlineCount(setups: Setup[]): number {
    return setups[0]?.roleList.length ?? 0;
}

/** The roles enabled in any setup. */
export function allEnabledRoles(setups: Setup[]): Role[] {
    const roles = new Set<Role>();
    for (const setup of setups) {
        for (const role of setup.enabledRoles) roles.add(role);
    }
    return [...roles];
}

/** The modifiers enabled in any setup. */
export function allEnabledModifiers(setups: Setup[]): ModifierID[] {
    const modifiers = new Set<ModifierID>();
    for (const setup of setups) {
        for (const [modifier] of setup.modifierSettings) modifiers.add(modifier);
    }
    return [...modifiers];
}

/** Returns a copy of `setups` where every role list has `length` outlines, like the server keeps them. */
export function withRoleListLength(setups: Setup[], length: number): Setup[] {
    return setups.map(setup => {
        const roleList: RoleOutline[] = setup.roleList.slice(0, length);
        while (roleList.length < length) roleList.push([{ roleSet: "any" }]);
        return { ...setup, roleList };
    });
}

/**
 * Whether every setup has the modifier enabled. In a game, the client doesn't know which setup
 * the game got, so this is the only time it knows for sure that the modifier is on.
 */
export function modifierInEverySetup(setups: Setup[], modifier: ModifierID): boolean {
    return setups.length > 0 && setups.every(setup => setup.modifierSettings.some(([id]) => id === modifier));
}

/**
 * An outline slot, as text that renders as outline keywords: "3: Town Common" with one setup,
 * or every setup's outline in the slot, like "A3: Town Common B3: Mafia Support".
 * @param roleLists Every setup's role list, in setup order.
 */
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
