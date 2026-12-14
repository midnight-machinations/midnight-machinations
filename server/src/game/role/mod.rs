// #![allow(clippy::single_match, reason = "May add more cases for more priorities later")]
use crate::game::role_list_generation::criteria::GenerationCriterion;
use crate::vec_set::VecSet;
use crate::game::prelude::*;

use serde::{Serialize, Deserialize};

use super::components::win_condition::WinCondition;
use super::{
    controllers::*, components::insider_group::InsiderGroupID,
    event::{
        on_midnight::{OnMidnightFold, OnMidnightPriority},
        on_whisper::{OnWhisper, WhisperFold, WhisperPriority}
    },
};

// The order of these is the order of `Role` (its `Ord`, and `Role::values()`).
// Each file holds one role: its struct, and a `#[partial_enum::variant]` impl
// with whichever of the methods below it overrides.
pub mod jailor;
pub mod villager;
pub mod drunk;
pub mod detective;
pub mod lookout;
pub mod spy;
pub mod tracker;
pub mod philosopher;
pub mod psychic;
pub mod auditor;
pub mod snoop;
pub mod gossip;
pub mod tally_clerk;
pub mod dreamwalker;
pub mod spotter;
pub mod seer;
pub mod doctor;
pub mod bodyguard;
pub mod cop;
pub mod bouncer;
pub mod engineer;
pub mod armorsmith;
pub mod steward;
pub mod vigilante;
pub mod veteran;
pub mod marksman;
pub mod deputy;
pub mod slayer;
pub mod rabblerouser;
pub mod escort;
pub mod medium;
pub mod reporter;
pub mod mayor;
pub mod transporter;
pub mod porter;
pub mod polymath;
pub mod nepotist;
pub mod employer;
pub mod intern;
pub mod priest;
pub mod insomniac;
pub mod town_common_wildcard;
pub mod godfather;
pub mod counterfeiter;
pub mod impostor;
pub mod necromancer;
pub mod recruiter;
pub mod mafioso;
pub mod mafia_killing_wildcard;
pub mod made_man;
pub mod consort;
pub mod framer;
pub mod maverick;
pub mod hypnotist;
pub mod pyrotechnician;
pub mod blackmailer;
pub mod cerenovous;
pub mod informant;
pub mod mortician;
pub mod prop_master;
pub mod disguiser;
pub mod forger;
pub mod reeducator;
pub mod ambusher;
pub mod mafia_support_wildcard;
pub mod jester;
pub mod revolutionary;
pub mod politician;
pub mod mercenary;
pub mod wild_card;
pub mod true_wildcard;
pub mod martyr;
pub mod santa_claus;
pub mod krampus;
pub mod chronokaiser;
pub mod witch;
pub mod scarecrow;
pub mod warper;
pub mod kidnapper;
pub mod pawn;
pub mod tailor;
pub mod lackey;
pub mod courtesan;
pub mod arsonist;
pub mod werewolf;
pub mod ojo;
pub mod puppeteer;
pub mod pyrolisk;
pub mod lich;
pub mod spiral;
pub mod kira;
pub mod warden;
pub mod yer;
pub mod juggernaut;
pub mod fiends_wildcard;
pub mod serial_killer;
pub mod troublemaker;
pub mod outfitter;
pub mod potion_master;
pub mod robber;
pub mod apostle;
pub mod transwarper;

pub(crate) mod common_role;

/// Per-role facts, from the roles' associated functions. A role overrides one
/// by defining a function of the same name (without `self`).
///
/// A fieldless enum with one variant per `RoleState` variant.
#[partial_enum::kind(RoleState)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize, PartialOrd, Ord)]
#[serde(rename_all = "camelCase")]
pub trait Role {
    pub fn values() -> VecSet<Role> {
        Self::ALL.iter().copied().collect()
    }

    #[partial_enum::per_variant]
    pub fn default_state(&self) -> RoleState {
        Variant::default().into()
    }

    #[partial_enum::into]
    pub fn new_state(&self, _game: &mut Game) -> RoleState {
        self.default_state()
    }

    pub fn maximum_count(&self, settings: &Settings) -> Option<u8> {
        if let Some(ModifierState::CustomRoleLimits(custom_role_limits)) = settings.modifiers.get_modifier_inner(ModifierID::CustomRoleLimits) {
            custom_role_limits.limits.get(self).copied()
        } else {
            self.default_maximum_count()
        }
    }

    pub fn default_maximum_count(&self) -> Option<u8> {
        None
    }

    pub fn defense(&self) -> DefensePower {
        DefensePower::None
    }

    pub fn role_list_generation_criteria(&self) -> Vec<GenerationCriterion> {
        vec![]
    }
}

/// A player's role, with its state. One variant per role, named after its
/// struct; discovered from the `#[partial_enum::variant]` blocks in the files
/// above.
///
/// Role behavior. A role overrides a method by defining one of the same name;
/// the bodies here are the defaults, where `self` is the whole `RoleState`.
#[partial_enum::define]
#[derive(Clone, Debug)]
pub trait RoleState {
    pub fn role(&self) -> Role {
        Role::from(self)
    }

    pub fn on_midnight(self, _game: &mut Game, _id: &AbilityID, _actor_ref: PlayerReference, _midnight_variables: &mut OnMidnightFold, _priority: OnMidnightPriority) {}

    pub fn controller_parameters_map(self, _game: &Game, _actor_ref: PlayerReference) -> ControllerParametersMap {
        ControllerParametersMap::default()
    }
    pub fn on_controller_selection_changed(self, _game: &mut Game, _actor_ref: PlayerReference, _id: ControllerID) {}
    pub fn on_validated_ability_input_received(self, _game: &mut Game, _actor_ref: PlayerReference, _input_player: PlayerReference, _ability_input: ControllerInput) {}

    pub fn create_visits_initialize_night(self, _game: &Game, _id: &AbilityID, _actor_ref: PlayerReference) -> Vec<Visit> {
        vec![]
    }

    pub fn send_player_chat_group_map(self, _game: &Game, _actor_ref: PlayerReference) -> PlayerChatGroupMap {
        PlayerChatGroupMap::new()
    }
    pub fn receive_player_chat_group_map(self, _game: &Game, _actor_ref: PlayerReference) -> PlayerChatGroupMap {
        PlayerChatGroupMap::new()
    }
    pub fn default_revealed_groups(self) -> VecSet<InsiderGroupID> {
        VecSet::new()
    }
    pub fn default_win_condition(self) -> WinCondition {
        common_role::default_win_condition(self.role())
    }

    pub fn on_phase_start(self, _game: &mut Game, _actor_ref: PlayerReference, _phase: PhaseType) {}
    pub fn on_ability_creation(self, _game: &mut Game, _actor_ref: PlayerReference, _event: &OnAbilityCreation, _fold: &mut OnAbilityCreationFold, _priority: OnAbilityCreationPriority) {}
    pub fn on_ability_deletion(self, _game: &mut Game, _actor_ref: PlayerReference, _event: &OnAbilityDeletion, _fold: &mut (), _priority: OnAbilityDeletionPriority) {}
    pub fn on_role_switch(self, _game: &mut Game, _actor_ref: PlayerReference, _event: &OnRoleSwitch, _fold: &mut (), _priority: ()) {}
    pub fn on_any_death(self, _game: &mut Game, _actor_ref: PlayerReference, _dead_player_ref: PlayerReference) {}
    pub fn on_grave_added(self, _game: &mut Game, _actor_ref: PlayerReference, _grave: GraveReference) {}
    pub fn on_conceal_role(self, _game: &mut Game, _actor_ref: PlayerReference, _player: PlayerReference, _concealed_player: PlayerReference) {}

    pub fn on_player_roleblocked(self, _game: &mut Game, _id: &AbilityID, _event: &OnPlayerRoleblocked, _fold: &mut OnMidnightFold, _priority: ()) {
        common_role::on_player_roleblocked(_id, _fold, _event.player);
    }
    pub fn on_visit_wardblocked(self, _game: &mut Game, _id: &AbilityID, _event: &OnVisitWardblocked, _fold: &mut OnMidnightFold, _priority: ()) {
        common_role::on_visit_wardblocked(_id, _fold, _event.visit);
    }
    pub fn on_player_possessed(self, _game: &mut Game, _id: &AbilityID, _event: &OnPlayerPossessed, _fold: &mut OnMidnightFold, _priority: ()) {}

    pub fn on_whisper(self, _game: &mut Game, _actor_ref: PlayerReference, _event: &OnWhisper, _fold: &mut WhisperFold, _priority: WhisperPriority) {}

    /// What the client is sent. By default, the role's own struct.
    #[partial_enum::per_variant(state)]
    pub fn get_client_ability_state(self, _game: &Game, _actor_ref: PlayerReference) -> ClientRoleStateEnum {
        ClientRoleStateEnum::new(Role::from(&state), state)
    }
}

/// A role's state as the client sees it: `{"type": "<role>", ..fields}`,
/// which is what an enum with `#[serde(tag = "type")]` would serialize to.
#[derive(Clone, Debug, Serialize)]
#[serde(transparent)]
pub struct ClientRoleStateEnum(serde_json::Value);

impl ClientRoleStateEnum {
    pub fn new(role: Role, state: impl Serialize) -> Self {
        let state = serde_json::to_value(state);
        debug_assert!(
            matches!(state, Ok(serde_json::Value::Object(_) | serde_json::Value::Null)),
            "the client state of {role:?} must serialize to a map or unit, not {state:?}"
        );
        let mut tagged = serde_json::Map::new();
        tagged.insert("type".to_owned(), serde_json::to_value(role).unwrap_or_default());
        // Unit structs and `()` serialize to null: just the tag.
        if let Ok(serde_json::Value::Object(fields)) = state {
            tagged.extend(fields);
        }
        Self(serde_json::Value::Object(tagged))
    }
}
