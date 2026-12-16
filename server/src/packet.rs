//! 
//! Examples of how serde serializes enum variants:
//! ```
//! use serde::{Serialize, Deserialize};
//! 
//! #[derive(Serialize, Deserialize)]
//! enum Test{
//!     Unit(i8),           // {"Unit": 6}
//!     Tuple(i8, bool),    // {"Tuple": [6, true]}
//!     Zero,               // "Zero"
//!     Struct{field: bool} // {"Struct": {"field": false}}
//! }
//! ```
//! Options:
//! Some(4).to_json_string()    // 4
//! None.to_json_string()       // null
//! 

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use vec1::Vec1;

use crate::{client_connection::ClientConnection, game::{GameOverReason, RejectStartReason, abilities_component::ability_id::AbilityID, chat::{ChatGroup, ChatMessage, ChatMessageIndex}, components::{fast_forward::FastForwardSetting, graves::{grave::Grave, grave_reference::GraveReference}, insider_group::InsiderGroupID, synopsis::PlayerSynopsis, tags::Tag}, controllers::{Controller, ControllerID, ControllerInput}, game_client::GameClientLocation, game_conclusion::GameConclusion, modifiers::ModifierSettings, phase::{PhaseState, PhaseType}, player::{PlayerIndex, PlayerReference}, role::{ClientRoleStateEnum, Role}, role_list::{RoleList, RoleOutline}, settings::{PhaseTimeSettings, Setup, SetupIndex}}, lobby::lobby_client::LobbyClient, room::RoomClientID, vec_map::VecMap, vec_set::VecSet, websocket_listener::RoomCode};


#[derive(Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RoomPreviewData {
    pub name: String,
    pub in_game: bool,
    pub players: Vec<(RoomClientID, String)>
}

#[derive(Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct HostDataPacketGameClient {
    pub name: String,
    pub client_type: GameClientLocation,
    pub connection: ClientConnection,
    pub host: bool,
}

#[derive(Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
#[serde(tag = "type")]
pub enum ToClientPacket{
    VoiceEnabled { enabled: bool },
    VoiceSession { session: Option<crate::voice::VoiceSession> },
    Pong,
    /// Sent once when a client connects. See [`crate::VERSION`].
    ServerVersion { version: &'static str },
    
    #[serde(rename_all = "camelCase")]
    RateLimitExceeded,
    
    ForcedDisconnect,
    #[serde(rename = "forcedOutsideLobby")]
    ForcedOutsideRoom,

    // Pre lobby
    #[serde(rename = "lobbyList", rename_all = "camelCase")]
    RoomList{
        #[serde(rename = "lobbies")]
        rooms: HashMap<RoomCode, RoomPreviewData>
    },
    #[serde(rename_all = "camelCase")]
    AcceptJoin{room_code: RoomCode, in_game: bool, player_id: RoomClientID, spectator: bool},
    RejectJoin{reason: RejectJoinReason},
    
    // Lobby
    #[serde(rename = "lobbyName")]
    RoomName{name: String},
    #[serde(rename_all = "camelCase")]
    YourId{player_id: RoomClientID},
    #[serde(rename_all = "camelCase")]
    LobbyClients{clients: VecMap<RoomClientID, LobbyClient>},
    PlayersHost{hosts: Vec<RoomClientID>},
    PlayersReady{ready: Vec<RoomClientID>},
    #[serde(rename_all = "camelCase")]
    PlayersLostConnection{lost_connection: Vec<RoomClientID>},
    StartGame,
    #[serde(rename_all = "camelCase")]
    RejectStart{reason: RejectStartReason},

    // Settings
    #[serde(rename_all = "camelCase")]
    RandomSeed{random_seed: Option<u64>},
    /// Every setup of the game mode. In a game, this doesn't say which setup the game got.
    Setups{setups: Vec<Setup>},

    // Host
    #[serde(rename_all = "camelCase")]
    HostData { clients: VecMap<RoomClientID, HostDataPacketGameClient>, fast_forward: FastForwardSetting },

    // Game
    GamePlayers{players: Vec<String>},
    GameInitializationComplete,
    BackToLobby,
    #[serde(rename_all = "camelCase")]
    YourPlayerIndex{player_index: PlayerIndex},
    YourSpectatorName{name: String},
    #[serde(rename_all = "camelCase")]
    YourFellowInsiders{fellow_insiders: VecSet<PlayerReference>},
    #[serde(rename_all = "camelCase")]
    Phase{phase: PhaseState, day_number: u8},
    #[serde(rename_all = "camelCase")]
    PhaseTimeLeft{seconds_left: Option<u16>},
    /// Whether the host has paused the game. While paused the phase timer is frozen.
    #[serde(rename_all = "camelCase")]
    GamePaused{paused: bool, allow_speech: bool},

    PlayerAlive{alive: Vec<bool>},
    #[serde(rename_all = "camelCase")]
    PlayerVotes{votes_for_player: VecMap<PlayerReference, u8>},

    #[serde(rename_all = "camelCase")]
    YourSendChatGroups{send_chat_groups: VecSet<ChatGroup>},
    #[serde(rename_all = "camelCase")]
    YourInsiderGroups{insider_groups: VecSet<InsiderGroupID>},

    #[serde(rename_all = "camelCase")]
    YourAllowedControllers{
        save: VecMap<ControllerID, Controller>
    },
    YourAllowedController{id: ControllerID, controller: Option<Controller>},

    #[serde(rename_all = "camelCase")]
    YourRoleLabels{role_labels: VecMap<PlayerReference, Role>},
    #[serde(rename_all = "camelCase")]
    YourPlayerTags{player_tags: VecMap<PlayerReference, Vec1<Tag>>},
    YourNotes{notes: Vec<String>},
    #[serde(rename_all = "camelCase")]
    YourCrossedOutOutlines{crossed_out_outlines: Vec<u8>},
    #[serde(rename_all = "camelCase")]
    YourCrossedOutRoles{crossed_out_roles: VecMap<Role, String>},
    #[serde(rename_all = "camelCase")]
    YourCallingCard{calling_card: Option<String>},
    YourConfessional{confessional: Option<String>},
    #[serde(rename_all = "camelCase")]
    YourRole{role: Role},

    #[serde(rename_all = "camelCase")]
    AbilityState{ability_id: AbilityID, ability_state: Option<ClientRoleStateEnum>},
    
    #[serde(rename_all = "camelCase")]
    YourVoteFastForwardPhase{fast_forward: FastForwardSetting},

    #[serde(rename_all = "camelCase")]
    AddChatMessages{chat_messages: VecMap<ChatMessageIndex, ChatMessage>},
    #[serde(rename_all = "camelCase")]
    AddGrave{grave: Grave, grave_ref: GraveReference},

    #[serde(rename_all = "camelCase")]
    NightMessages{chat_messages: Vec<ChatMessage>},

    GameOver{reason: GameOverReason},

    #[serde(rename_all = "camelCase")]
    GameResults {
        player_names: Vec<String>,
        conclusions: VecSet<GameConclusion>,
        role_list: RoleList,
        player_synopsis: PlayerSynopsis
    },
}

#[derive(Serialize, Debug, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub enum RejectJoinReason {
    GameAlreadyStarted,
    RoomFull,
    RoomDoesntExist,
    ServerBusy,

    PlayerTaken,
    PlayerDoesntExist,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ToServerPacket{
    SetVoiceEnabled { enabled: bool },
    Ping,
    // Pre Lobby
    #[serde(rename = "lobbyListRequest")]
    RoomListRequest,
    #[serde(rename_all = "camelCase")]
    ReJoin{room_code: RoomCode, player_id: RoomClientID},
    #[serde(rename_all = "camelCase")]
    Join{room_code: RoomCode},
    Host,
    Leave,
    #[serde(rename_all = "camelCase")]
    Kick{player_id: RoomClientID},
    #[serde(rename_all = "camelCase")]
    SetPlayerHost{player_id: RoomClientID},
    RelinquishHost,

    // Lobby
    SendLobbyMessage{text: String},
    SetSpectator{spectator: bool},
    SetName{name: String},
    ReadyUp{ready: bool},
    #[serde(rename = "setLobbyName")]
    SetRoomName{name: String},
    StartGame,

    // Settings
    #[serde(rename_all = "camelCase")]
    SetRandomSeed{random_seed: Option<u64>},
    /// Replaces every setup, as when loading a game mode.
    SetSetups{setups: Vec<Setup>},
    /// Adds a copy of the last setup to the end.
    AddSetup,
    RemoveSetup{setup: SetupIndex},
    SetSetupWeight{setup: SetupIndex, weight: u32},
    #[serde(rename_all = "camelCase")]
    SetRoleList{setup: SetupIndex, role_list: RoleList},
    #[serde(rename_all = "camelCase")]
    SetRoleOutline{setup: SetupIndex, index: u8, role_outline: RoleOutline},
    #[serde(rename_all = "camelCase")]
    SimplifyRoleList{setup: SetupIndex},
    #[serde(rename_all = "camelCase")]
    SetPhaseTime{setup: SetupIndex, phase: PhaseType, time: u16},
    #[serde(rename_all = "camelCase")]
    SetPhaseTimes{setup: SetupIndex, phase_time_settings: PhaseTimeSettings},
    #[serde(rename_all = "camelCase")]
    SetEnabledRoles{setup: SetupIndex, roles: Vec<Role>},
    #[serde(rename_all = "camelCase")]
    SetModifierSettings{setup: SetupIndex, modifier_settings: ModifierSettings},

    // Host
    HostDataRequest,
    HostForceBackToLobby,
    HostForceEndGame,
    #[serde(rename_all = "camelCase")]
    HostForceSkipPhase { fast_forward: FastForwardSetting },
    HostForceSetPlayerName { id: RoomClientID, name: String },
    HostSetPaused { paused: bool },
    HostSetPauseAllowsSpeech { allowed: bool },

    // Game
    SendSpectatorMessage{text: String},
    SaveNotes{notes: Vec<String>},
    #[serde(rename_all = "camelCase")]
    SaveCrossedOutOutlines{crossed_out_outlines: Vec<u8>},
    /// Crosses out a role in the game mode overview, or restores it if `reason` is null.
    SetCrossedOutRole{role: Role, reason: Option<String>},
    RestoreCrossedOutRoles,
    #[serde(rename_all = "camelCase")]
    SaveCallingCard{calling_card: Option<String>},

    // ControllerInput
    #[serde(rename_all = "camelCase")]
    ControllerInput{controller_input: ControllerInput},
    // Role-specific
    #[serde(rename_all = "camelCase")]
    SetConsortOptions{
        roleblock: bool,
        
        you_were_roleblocked_message: bool,
        you_survived_attack_message: bool,
        you_were_guarded_message: bool,
        you_were_transported_message: bool,
        you_were_possessed_message: bool,
        you_were_wardblocked_message: bool,
    },

    #[serde(rename_all = "camelCase")]
    VoteFastForwardPhase{fast_forward: FastForwardSetting},
}
