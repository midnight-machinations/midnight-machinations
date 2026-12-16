import { ChatFilter } from "./chatFilter";
import { WikiArticleLink } from "../components/WikiArticleLink";
import { ListMapData } from "../ListMap";
import { ControllerInput } from "./controllerInput";
import { PhaseType, PhaseTimes, PlayerIndex, State, Verdict, FastForwardSetting } from "./gameState.d";
import { ToClientPacket, ToServerPacket } from "./packet";
import { RoleList, RoleOutline } from "./roleListState.d";
import { Setup } from "./setups";
import { Role } from "./roleState.d";
import { ModifierID, ModifierState } from "./modifiers";

export type Server = {
    ws: WebSocket | null,

    open(): Promise<boolean>;
    sendPacket(packets: ToServerPacket): void;
    close(): void;
}

export type StateEventType = ToClientPacket["type"] | "tick" | "filterUpdate" | "openGameMenu" | "closeGameMenu" | "whisperChatOpenOrClose" | "connectionClosed";
export type StateListener = (type?: StateEventType) => void;

export type GameManager = {

    setDisconnectedState(): Promise<void>;
    setLobbyState(): void;
    setGameState(): void;
    setSpectatorGameState(): void;
    setOutsideLobbyState(): Promise<boolean>;
    

    state: State,
    updateChatFilter(filter: ChatFilter): void,

    server: Server,
    listeners: StateListener[],

    addStateListener(listener: StateListener): void;
    removeStateListener(listener: StateListener): void;
    invokeStateListeners(type?: StateEventType): void;

    setPrependWhisperFunction: (f: ((index: PlayerIndex) => void)) => void;
    prependWhisper: (index: PlayerIndex) => void;

    wikiArticleCallbacks: ((article: WikiArticleLink | null) => void)[];
    addSetWikiArticleCallback: (callback: ((article: WikiArticleLink | null) => void)) => void;
    removeSetWikiArticleCallback: (callback: ((article: WikiArticleLink | null) => void)) => void;
    setWikiArticle: (article: WikiArticleLink | null) => void;

    leaveGame(): void;

    sendLobbyListRequest(): void;
    /**
     * @returns A promise that will be fulfilled as true if the join was 
     *          successful and false if the join was unsuccessful
     */
    sendHostPacket(): Promise<boolean>;
    /**
     * @returns A promise that will be fulfilled as true if the join was 
     *          successful and false if the join was unsuccessful
     */
    sendRejoinPacket(roomCode: number, playerId: number): Promise<boolean>;
    /**
     * @returns A promise that will be fulfilled as true if the join was 
     *          successful and false if the join was unsuccessful
     */
    sendJoinPacket(roomCode: number): Promise<boolean>;
    sendKickPlayerPacket(playerId: number): void;
    sendSetPlayerHostPacket(playerId: number): void;
    sendRelinquishHostPacket(): void;
    sendSetSpectatorPacket(spectator: boolean): void;
    sendSetNamePacket(name: string): void;
    sendReadyUpPacket(ready: boolean): void;
    sendSendLobbyMessagePacket(text: string): void;
    sendSendSpectatorMessagePacket(text: string): void;
    sendSetLobbyNamePacket(name: string): void;
    sendStartGamePacket(): Promise<boolean>;
    sendBackToLobbyPacket(): void;
    sendSetPhaseTimePacket(setup: number, phase: PhaseType, time: number): void;
    sendSetPhaseTimesPacket(setup: number, phaseTimeSettings: PhaseTimes): void;
    sendSetRoleListPacket(setup: number, roleListEntries: RoleList): void;
    /** Replaces every setup, as when loading a game mode. */
    sendSetSetupsPacket(setups: Setup[]): void;
    /** Adds a copy of the last setup. */
    sendAddSetupPacket(): void;
    sendRemoveSetupPacket(setup: number): void;
    sendSetSetupWeightPacket(setup: number, weight: number): void;
    sendSetRandomSeedPacket(randomSeed: number | null): void;
    sendSetRoleOutlinePacket(setup: number, index: number, roleOutline: RoleOutline): void;
    sendSimplifyRoleListPacket(setup: number): void;
    
    sendJudgementPacket(judgement: Verdict): void;
    sendSaveWillPacket(will: string): void;
    sendSaveNotesPacket(notes: string[]): void;
    sendSaveCrossedOutOutlinesPacket(crossedOutOutlines: number[]): void;
    /** Crosses out `role` in the game mode overview, or restores it if `reason` is null. */
    sendSetCrossedOutRolePacket(role: Role, reason: string | null): void;
    sendRestoreCrossedOutRolesPacket(): void;
    sendSaveCallingCardPacket(notes: string): void;
    sendSendChatMessagePacket(text: string, block: boolean, controllingPlayer?: PlayerIndex): void;
    sendSendWhisperPacket(playerIndex: number, text: string, controllingPlayer?: PlayerIndex): void;
    sendEnabledRolesPacket(setup: number, roles: Role[]): void;
    sendModifierSettingsPacket(setup: number, modifiers: ListMapData<ModifierID, ModifierState>): void;

    sendControllerInput(input: ControllerInput): void;
    sendSetConsortOptions(
        roleblock: boolean, 
        youWereRoleblockedMessage: boolean, 
        youSurvivedAttackMessage: boolean, 
        youWereGuardedMessage: boolean, 
        youWereTransportedMessage: boolean, 
        youWerePossessedMessage: boolean, 
        yourTargetWasJailedMessage: boolean
    ): void

    sendVoteFastForwardPhase(fastForward: FastForwardSetting): void;
    sendHostDataRequest(): void;
    sendHostEndGamePacket(): void;
    sendHostSkipPhase(fastForward: FastForwardSetting): void;
    sendHostSetPlayerNamePacket(player_id: number, name: string): void;
    sendHostSetPaused(paused: boolean): void;
    sendHostSetPauseAllowsSpeech(allowed: boolean): void;

    messageListener(serverMessage: ToClientPacket): void;

    tick(timePassedMs: number): void;

}

export declare function createGameManager(): GameManager;