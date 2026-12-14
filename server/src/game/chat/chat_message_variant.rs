use serde::Serialize;
use crate::{game::{components::synopsis::Synopsis, prelude::*, role::{auditor::AuditorResult, engineer::TrapState, kira::KiraResult, krampus::KrampusAbility}, role_outline_reference::OutlineIndex, verdict::Verdict}, vec_set::VecSet};

#[derive(Clone, Debug, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "camelCase")]
#[serde(tag = "type")]
pub enum MessageSender {
    Player{player: PlayerReference},
    Spectator{name: String},
    Jailor,
    Reporter,
    LivingToDead{player: PlayerReference},
}

// Determines message color
#[derive(PartialOrd, Ord, Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
#[serde(tag = "type")]
pub enum ChatMessageVariant {
    LobbyMessage {
        sender: String,
        text: String
    },

    #[serde(rename_all = "camelCase")]
    Normal{
        message_sender: MessageSender, 
        text: String,
        block: bool,
    },

    #[serde(rename_all = "camelCase")]
    Whisper{
        from_player_index: PlayerReference, 
        to_player_index: PlayerReference, 
        text: String
    },

    BroadcastWhisper {
        whisperer: PlayerReference, 
        whisperee: PlayerReference 
    },

    RoleAssignment{role: Role},
    GainedRoleAbility{role: Role},
    PlayerDied{grave: Grave},
    PlayersRoleRevealed{player: PlayerReference, role: Role},
    PlayersRoleConcealed{player: PlayerReference},
    TagAdded{player: PlayerReference, tag: Tag},
    TagRemoved{player: PlayerReference, tag: Tag},
    
    #[serde(rename_all = "camelCase")]
    GameOver { synopsis: Synopsis },
    #[serde(rename_all = "camelCase")]
    PlayerQuit{player_index: PlayerReference, game_over: bool},


    
    #[serde(rename_all = "camelCase")]
    PhaseChange{
        phase: PhaseState, 
        day_number: u8
    },
    #[serde(rename_all = "camelCase")]
    ConfessionalsPhase{
        phase: PhaseState,
        day_number: u8
    },
    /* Trial */
    #[serde(rename_all = "camelCase")]
    TrialInformation{
        required_votes: u8, 
        trials_left: u8
    },

    #[serde(rename_all = "camelCase")]
    Voted {
        voter: PlayerReference, 
        votee: Option<PlayerReference> 
    },
    #[serde(rename_all = "camelCase")]
    PlayerNominated{
        player_index: PlayerReference,
        players_voted: Vec<PlayerReference>
    },
    #[serde(rename_all = "camelCase")]
    JudgementVerdict{
        voter_player_index: PlayerReference, 
        verdict: Verdict
    },
    #[serde(rename_all = "camelCase")]
    TrialVerdict {
        player_on_trial: PlayerReference, 
        innocent: u8, 
        guilty: u8 
    },
    #[serde(rename_all = "camelCase")]
    WitnessesCalled {
        player_on_trial: PlayerReference,
        witnesses: Vec<PlayerReference> 
    },
    
    /* Misc */
    #[serde(rename_all = "camelCase")]
    AbilityUsed{
        player: PlayerReference,
        ability_id: ControllerID,
        selection: ControllerSelection
    },

    #[serde(rename_all = "camelCase")]
    PhaseFastForwarded,
    GamePaused,
    GameResumed,

    /* Role-specific */
    #[serde(rename_all = "camelCase")]
    PlayerEnfranchised{player_index: PlayerReference},
    InvalidWhisper,
    #[serde(rename_all = "camelCase")]
    PoliticianCountdownStarted,
    #[serde(rename_all = "camelCase")]
    ReporterReport{report: String},
    #[serde(rename_all = "camelCase")]
    PlayerIsBeingInterviewed{player_index: PlayerReference},
    #[serde(rename_all = "camelCase")]
    JailedTarget{player_index: PlayerReference},
    #[serde(rename_all = "camelCase")]
    JailedSomeone{player_index: PlayerReference},
    MediumHauntStarted{medium: PlayerReference, player: PlayerReference},
    MediumSeance{medium: PlayerReference, player: PlayerReference},
    MediumExists,
    VotesHidden{value: bool},
    #[serde(rename_all = "camelCase")]
    DeputyKilled{shot: PlayerReference},
    #[serde(rename_all = "camelCase")]
    DeputyShotYou,
    #[serde(rename_all = "camelCase")]
    WardenPlayersImprisoned{players: VecSet<PlayerReference>},
    WerewolfTracked,
    PuppeteerPlayerIsNowMarionette{player: PlayerReference},
    RecruiterPlayerIsNowRecruit{player: PlayerReference},
    
    NextKrampusAbility { ability: KrampusAbility },

    SomeoneSurvivedYourAttack,
    YouSurvivedAttack,
    YouGuardedSomeone,
    YouWereGuarded,
    YouDied,
    YouWereAttacked,
    YouAttackedSomeone,

    YouArePoisoned,

    /*
        Night Information
    */
    RoleBlocked,
    Wardblocked,

    DetectiveResult {suspicious: bool},
    LookoutResult{players: Vec<PlayerReference>},
    TrackerResult{players: Vec<PlayerReference>},
    SeerResult{enemies: bool},
    SpyMafiaVisit{players: Vec<PlayerReference>},
    #[serde(rename_all = "camelCase")]
    SpyBug{visit_tags: Vec<VisitTag>},
    PsychicGood{player: PlayerReference},
    PsychicEvil{first: PlayerReference, second: PlayerReference},
    PsychicFailed,
    #[serde(rename_all = "camelCase")]
    AuditorResult{outline_index: OutlineIndex, result: AuditorResult},
    #[serde(rename_all = "camelCase")]
    DreamwalkerResult{result: VecSet<Role>},
    DreamwalkerTarget{target: PlayerReference},
    SnoopResult{townie: bool},
    PolymathSnoopResult{inno: bool},
    PotionMasterLoyalists{counts: Vec<(GameConclusion, u8)>},
    #[serde(rename_all = "camelCase")]
    SeerRoleChanges{role_changes: u8, role_changes_tonight: u8},
    GossipResult{enemies: bool},
    #[serde(rename_all = "camelCase")]
    TallyClerkResult{evil_count: u8},

    TrapState{state: TrapState},
    TrapStateEndOfNight{state: TrapState},
    
    #[serde(rename_all = "camelCase")]
    FragileVestBreak{player_with_vest: PlayerReference, defense: DefensePower},

    Transported,

    Silenced,
    Brained,
    #[serde(rename_all = "camelCase")]
    GodfatherBackup{backup: Option<PlayerReference>},
    #[serde(rename_all = "camelCase")]
    GodfatherBackupKilled{backup: PlayerReference},
    

    #[serde(rename_all = "camelCase")]
    PlayerRoleAndAlibi { player: PlayerReference, role: Role, will: String },
    #[serde(rename_all = "camelCase")]
    InformantResult{
        player: PlayerReference,
        role: Role,
        visited_by: Vec<PlayerReference>,
        visited: Vec<PlayerReference>,
        win_condition: WinCondition
    },
    #[serde(rename_all = "camelCase")]
    AmbusherCaught{ambusher: PlayerReference},

    YouWerePossessed,
    TargetsMessage{message: Box<ChatMessageVariant>},
    PlayerForwardedMessage{forwarder: PlayerReference, message: Box<ChatMessageVariant>},
    TargetHasRole { role: Role },
    #[serde(rename_all = "camelCase")]
    TargetHasWinCondition { win_condition: WinCondition },

    #[serde(rename_all = "camelCase")]
    WerewolfTrackingResult{tracked_player: PlayerReference, players: Vec<PlayerReference>},

    RevolutionaryWon,
    ChronokaiserSpeedUp{percent: u32},
    MercenaryYouAreAHit,
    MercenaryResult{hit: bool},
    MercenaryHits{roles: VecSet<Role>},
    PawnVisitedYou,
    KiraResult{result: KiraResult},
    MartyrRevealed { martyr: PlayerReference },
    MartyrWon,
    MartyrFailed,
    WildcardConvertFailed{ role: Role },
}