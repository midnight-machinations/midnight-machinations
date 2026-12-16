import { VoiceSession } from "../voice/types";
import { PhaseType, PlayerIndex, PhaseTimes, Tag, LobbyClientID, ChatGroup, PhaseState, LobbyClient, InsiderGroup, GameClient, UnsafeString, FastForwardSetting, WinCondition, Conclusion } from "./gameState.d"
import { Grave, GraveIndex } from "./graveState"
import { ChatMessage, ChatMessageIndex } from "../components/ChatMessage"
import { RoleList, RoleOutline } from "./roleListState.d"
import { SetupPacketData } from "./setups"
import { AbilityID, Role, RoleState } from "./roleState.d"
import { KiraGuess } from "../menu/game/gameScreenContent/AbilityMenu/ControllerSelectionTypes/KiraSelectionMenu"
import { ControllerInput, ControllerID, SavedController } from "./controllerInput"
import { ListMapData } from "../ListMap"
import { ModifierID, ModifierState } from "./modifiers"

export type LobbyPreviewData = {
    name: UnsafeString,
    inGame : boolean,
    players: [LobbyClientID, UnsafeString][]
}

export type ToClientPacket = {
    type: "voiceEnabled",
    enabled: boolean
} | {
    type: "voiceSession",
    session: VoiceSession | null
} | {
    type: "pong",
} | {
    type: "serverVersion",
    version: string
} | {
    type: "hostData",
    fastForward: FastForwardSetting,
    clients: ListMapData<LobbyClientID, GameClient>
} | {
    type: "rateLimitExceeded",
} | {
    type: "forcedOutsideLobby"
} | {
    type: "forcedDisconnect"
} | {
    type: "lobbyList",
    lobbies: Record<number, LobbyPreviewData>,
} | {
    type: "acceptJoin",
    roomCode: number,
    inGame: boolean,
    playerId: number,
    spectator: boolean
} | {
    type: "rejectJoin",
    reason: string
} | 
// Lobby
{
    type: "yourId",
    playerId: LobbyClientID
} | {
    type: "lobbyClients",
    clients: ListMapData<LobbyClientID, LobbyClient>
} | {
    type: "lobbyName",
    name: UnsafeString
} | {
    type: "yourPlayerIndex",
    playerIndex: PlayerIndex
} | {
    type: "yourSpectatorName",
    name: UnsafeString
} | {
    type: "yourFellowInsiders",
    fellowInsiders: PlayerIndex[]
} | {
    type: "rejectStart",
    reason: string
} | {
    type: "playersHost",
    hosts: LobbyClientID[],
} | {
    type: "playersReady",
    ready: LobbyClientID[],
} | {
    type: "playersLostConnection",
    lostConnection: LobbyClientID[],
} | {
    type: "startGame"
} | {
    type: "gameInitializationComplete"
} | {
    type: "backToLobby",
} | {
    type: "gamePlayers",
    players: UnsafeString[]
} | {
    type: "randomSeed", 
    randomSeed: number | null,
} | {
    /** Every setup of the game mode. In a game, this doesn't say which setup the game got. */
    type: "setups",
    setups: SetupPacketData[]
} |
// Game
{
    type: "phase",
    phase: PhaseState, 
    dayNumber: number, 
} | {
    type: "phaseTimeLeft",
    secondsLeft: number | null
} | {
    type: "gamePaused",
    paused: boolean,
    allowSpeech: boolean
} |{
    type: "playerAlive", 
    alive: [boolean]
} | {
    type: "playerVotes",
    votesForPlayer: ListMapData<number, number> 
} | {
    type: "yourSendChatGroups",
    sendChatGroups: ChatGroup[]
} | {
    type: "yourInsiderGroups",
    insiderGroups: InsiderGroup[]
} | {
    type: "yourAllowedControllers",
    save: ListMapData<ControllerID, SavedController>,
} | {
    type: "yourAllowedController",
    id: ControllerID, 
    controller: SavedController
} | {
    type: "yourRoleLabels",
    roleLabels: ListMapData<PlayerIndex, Role> 
} | {
    type: "yourPlayerTags",
    playerTags: ListMapData<PlayerIndex, Tag[]> 
} | {
    type: "yourNotes",
    notes: UnsafeString[]
} | {
    type: "yourCrossedOutOutlines",
    crossedOutOutlines: number[]
} | {
    type: "yourCrossedOutRoles",
    crossedOutRoles: ListMapData<Role, UnsafeString>
} | {
    type: "yourCallingCard", 
    callingCard: UnsafeString | null
} | {
    type: "yourConfessional",
    confessional: UnsafeString | null
} | {
    type: "yourRole",
    role: Role    
} | {
//     type: "yourRoleState",
//     roleState: RoleState
// } | {
    type: "abilityState",
    abilityId: AbilityID,
    abilityState: RoleState | null
} | {
    type: "yourVoteFastForwardPhase",
    fastForward: FastForwardSetting
} | {
    type: "addChatMessages",
    chatMessages: [ChatMessageIndex, ChatMessage][]
} | {
    type: "nightMessages",
    chatMessages: ChatMessage[]
} | {
    type: "addGrave",
    grave: Grave,
    graveRef: GraveIndex,
} | {
    type: "gameOver",
    reason: "reachedMaxDay" | "concluded"
} | {
    type: "gameResults",
    playerNames: string[],
    conclusions: Conclusion[],
    roleList: RoleList,
    playerSynopsis: PlayerSynopsis
} | {
    type: "yourPitchforkVote",
    player: PlayerIndex | null
}

export type PlayerSynopsis = {
    outlineAssignment: {
        role: Role,
        winCondition: WinCondition,
        insiderGroups: InsiderGroup[],
        roleOutlineIndex: number,
        player: PlayerIndex
    }
    latestAlibi: string,
    crumbs: SynopsisCrumb[],
    index: number,
    won: boolean
}

export type SynopsisCrumb = {
    night: number | null,
} & (
    | { roleChange: Role, }
    | { winConditionChange: WinCondition, }
    | { insiderGroupChange: InsiderGroup[] }
    | { died: null, }
    | { grave: Grave, }
)

export type ToServerPacket = {
    type: "setVoiceEnabled",
    enabled: boolean
} | {
    type: "ping",
} | {
    type: "lobbyListRequest",
} | {
    type: "hostDataRequest",
} | {
    type: "reJoin",
    roomCode: number,
    playerId: number,
} | {
    type: "join", 
    roomCode: number
} | {
    type: "host",
} | {
    type: "kick",
    playerId: number
} | {
    type: "setPlayerHost",
    playerId: number
} | {
    type: "relinquishHost",
}
// Lobby
| {
    type: "setSpectator",
    spectator: boolean
} | {
    type: "setName", 
    name: string
} | {
    type: "readyUp", 
    ready: boolean
} | {
    type: "sendLobbyMessage",
    text: string
} | {
    type: "setLobbyName", 
    name: string
} | {
    type: "startGame",
} | {
    type: "setRoleList", 
    setup: number,
    roleList: RoleList,
} | {
    type: "setRandomSeed", 
    randomSeed: number | null,
} | {
    type: "setSetups",
    setups: SetupPacketData[]
} | {
    type: "addSetup"
} | {
    type: "removeSetup",
    setup: number
} | {
    type: "setSetupWeight",
    setup: number,
    weight: number
} | {
    type: "setRoleOutline", 
    setup: number,
    index: number,
    roleOutline: RoleOutline
} | {
    type: "simplifyRoleList",
    setup: number
} | {
    type: "setPhaseTime", 
    setup: number,
    phase: PhaseType, 
    time: number
} | {
    type: "setPhaseTimes", 
    setup: number,
    phaseTimeSettings: PhaseTimes
} | {
    type: "setEnabledRoles", 
    setup: number,
    roles: Role[], 
} | {
    type: "setModifierSettings",
    setup: number,
    modifierSettings: {
        modifiers: ListMapData<ModifierID, ModifierState>,
    }
} | {
    type: "enableModifier",
    modifier: ModifierID
} | {
    type: "disableModifier",
    modifier: ModifierID
} |
// Game
{
    type: "sendSpectatorMessage",
    text: string
} | {
    type: "saveNotes", 
    notes: string[]
} | {
    type: "saveCrossedOutOutlines",
    crossedOutOutlines: number[]
} | {
    type: "setCrossedOutRole",
    role: Role,
    reason: string | null
} | {
    type: "restoreCrossedOutRoles"
} | {
    type: "saveCallingCard", 
    callingCard: string | null
} | {
    type: "leave",
} | {
    type: "controllerInput",
    controllerInput: ControllerInput
} | {
    type: "setKiraGuess",
    guesses: [PlayerIndex, KiraGuess][]
} | {
    type: "setConsortOptions",
    roleblock: boolean,
    
    youWereRoleblockedMessage: boolean,
    youSurvivedAttackMessage: boolean,
    youWereGuardedMessage: boolean,
    youWereTransportedMessage: boolean,
    youWerePossessedMessage: boolean,
    youWereWardblockedMessage: boolean
} | {
    type: "voteFastForwardPhase",
    fastForward: FastForwardSetting
} | {
    type: "hostForceBackToLobby"
} | {
    type: "hostForceEndGame",
} | {
    type: "hostForceSkipPhase",
    fastForward: FastForwardSetting,
} | {
    type: "hostForceSetPlayerName",
    id: number,
    name: string
} | {
    type: "hostSetPaused",
    paused: boolean
} | {
    type: "hostSetPauseAllowsSpeech",
    allowed: boolean
}