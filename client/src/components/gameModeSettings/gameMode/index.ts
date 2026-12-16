import { PhaseTimes } from "../../../game/gameState.d";
import { ModifierID, ModifierState } from "../../../game/modifiers";
import { RoleList } from "../../../game/roleListState.d";
import { Role } from "../../../game/roleState.d";
import { ListMapData } from "../../../ListMap";


// The format field can be any string - it represents the ID of the last migration applied
export type CurrentFormat = string;

export type GameModeStorage = {
    format: CurrentFormat,
    gameModes: GameMode[]
};

export type GameMode = {
    name: string,
    // A mapping from number-of-players to game mode data
    data: Record<number, GameModeData>
};

/**
 * A game mode for one player count: one or more setups.
 * When a game starts, one setup is picked at random, with probability proportional to its weight.
 * Every setup's role list has the same length.
 */
export type GameModeData = {
    setups: Setup[]
}

export type Setup = {
    weight: number,
    roleList: RoleList,
    phaseTimes: PhaseTimes,
    enabledRoles: Role[],
    modifierSettings: ListMapData<ModifierID, ModifierState>
}

export type ShareableGameMode = GameModeData & { format: CurrentFormat, name: string }