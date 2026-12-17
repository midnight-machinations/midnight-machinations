import ListMap from "../ListMap"
import GameState, { LobbyClient, LobbyState, PhaseTimes, Player, LobbyClientID, PlayerGameState, UnsafeString } from "./gameState.d"
import { AbilityID, abilityIdToString, Role, RoleState } from "./roleState.d"


export function defaultPhaseTimes(): PhaseTimes {
    return {
        briefing: 45,
        obituary: 20,
        discussion: 100,
        nomination: 35,
        adjournment: 60,
        testimony: 30,
        judgement: 30,
        finalWords: 10,
        dusk: 30,
        night: 60,
    }
}

export function createLobbyState(): LobbyState {
    return {
        stateType: "lobby",
        roomCode: 0,
        lobbyName: "Midnight Machinations Lobby",

        myId: null,

        randomSeed: null,
        setups: [],

        players: new ListMap<LobbyClientID, LobbyClient>(),
        chatMessages: new ListMap(),
    }
}

export function createGameState(): GameState {
    return {
        stateType: "game",
        roomCode: 0,
        lobbyName: "",

        initialized: false,

        myId: null,

        chatMessages : new ListMap(),
        graves: new ListMap(),
        players: [],
        
        phaseState: {type:"briefing"},
        timeLeftMs: 0,
        longestTimeLeftMsThisPhase: null,
        dayNumber: 1,


        chatFilter: null,
        fastForward: {type:"none"},
        
        randomSeed: null,
        setups: [],

        ticking: true,
        paused: false,
        pauseAllowsSpeech: false,

        clientState: createPlayerGameState(),
        host: null,

        missedChatMessages: false
    }
}

export function createPlayerGameState(): PlayerGameState {
    return {
        type: "player",

        myIndex: 0,
        
        myRole: "detective" as Role,
        abilityStates: new ListMap<AbilityID, RoleState>([],(a,b)=>abilityIdToString(a) === abilityIdToString(b)),

        savedControllers: [],

        notes: [],
        crossedOutOutlines: [],
        crossedOutRoles: [],
        callingCard: "",
        confessional: null,

        fellowInsiders: [],

        sendChatGroups: [],
        insiderGroups: [],

        missedWhispers: []
    }
}

export function createPlayer(name: UnsafeString, index: number): Player {
    return{
        name: name,
        index: index,
        numVoted: 0,
        alive: true,
        roleLabel: null,
        playerTags: [],

        toString() {
            return ""+(this.index+1)+": " + this.name;
        }
    }
}


