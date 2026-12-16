use std::iter::once;
use crate::game::prelude::*;
use crate::game::role_outline_reference::RoleOutlineReference;
use crate::game::settings::Setup;
use crate::vec_map::VecMap;
use crate::vec_set::VecSet;
use rand::prelude::SliceRandom;
use serde::{Deserialize, Serialize};


#[derive(Clone, Debug, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Auditor{
    pub previously_given_results: VecMap<RoleOutlineReference, AuditorResult>,
}

/// What the Auditor learned about an outline slot, in every setup of the game mode, indexed by setup.
/// In the setup the game got, the roles include the slot's real role (unless the Auditor is confused).
/// In the other setups, they're roles the slot could have generated.
/// `None` means that setup's outline can only generate one role, so there is nothing to learn about it.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "camelCase")]
pub struct AuditorResult(pub Vec<Option<VecSet<Role>>>);

pub(super) const MAXIMUM_COUNT: Option<u8> = None;
pub(super) const DEFENSE: DefensePower = DefensePower::None;

impl RoleStateTrait for Auditor {
    type ClientAbilityState = Auditor;
    fn on_midnight(mut self, game: &mut Game, _id: &AbilityID, actor_ref: PlayerReference, midnight_variables: &mut OnMidnightFold, priority: OnMidnightPriority) {

        if priority != OnMidnightPriority::Investigative {return;}
        if actor_ref.night_blocked(midnight_variables) {return;}
        
        let Some(TwoRoleOutlineOptionSelection(first, second)) = ControllerID::role(actor_ref, Role::Auditor, 0).get_two_role_outline_option_selection(game).cloned()else{return};

        if let Some(chosen_outline) = first{
            let result = Self::get_result(game, chosen_outline, Confused::is_confused(game, actor_ref));
            actor_ref.push_night_message(midnight_variables, ChatMessageVariant::AuditorResult {
                outline_index: chosen_outline.index(),
                result: result.clone(),
            });

            self.previously_given_results.insert(chosen_outline, result);
        }

        if let Some(chosen_outline) = second{
            let result = Self::get_result(game, chosen_outline, Confused::is_confused(game, actor_ref));
            actor_ref.push_night_message(midnight_variables, ChatMessageVariant::AuditorResult {
                outline_index: chosen_outline.index(),
                result: result.clone()
            });

            self.previously_given_results.insert(chosen_outline, result);
        }

        actor_ref.edit_role_ability_helper(game, self);
    }
    fn controller_parameters_map(self, game: &Game, actor_ref: PlayerReference) -> ControllerParametersMap {
        ControllerParametersMap::builder(game)
            .id(ControllerID::role(actor_ref, Role::Auditor, 0))
            .available_selection(AvailableTwoRoleOutlineOptionSelection(
                RoleOutlineReference::all_outlines(game)
                    .filter(|o|!self.previously_given_results.contains(o))
                    .filter(|o|Self::can_learn_anything(game, *o))
                    .map(Some)
                    .chain(once(None))
                    .collect()
            ))
            .night_typical(actor_ref)
            .build_map()
    }
    fn create_visits_initialize_night(self, game: &Game, _id: &AbilityID, actor_ref: PlayerReference) -> Vec<Visit> {
        let mut out = common_role::convert_controller_selection_to_visits(
            game,
            actor_ref,
            ControllerID::role(actor_ref, Role::Auditor, 0),
            false
        );
        out.iter_mut().for_each(|v|{
            v.transport_immune = true;
            v.indirect = true;
        });
        out
    }
}

impl Auditor{
    const MAX_RESULT_COUNT: usize = 4;

    /// The enabled roles the outline slot could generate in a setup.
    fn possible_roles(setup: &Setup, chosen_outline: RoleOutlineReference) -> Vec<Role> {
        setup.role_list.0.get(chosen_outline.index() as usize)
            .map(|outline| outline
                .get_all_roles()
                .into_iter()
                .filter(|role| setup.enabled_roles.contains(role))
                .collect()
            )
            .unwrap_or_default()
    }

    /// Whether auditing this slot could tell the Auditor anything:
    /// in at least one setup, the slot could generate more than one role.
    fn can_learn_anything(game: &Game, chosen_outline: RoleOutlineReference) -> bool {
        game.setups.iter().any(|setup| Self::possible_roles(setup, chosen_outline).len() > 1)
    }

    pub fn get_result(game: &mut Game, chosen_outline: RoleOutlineReference, confused: bool) -> AuditorResult {
        let real_role = chosen_outline.deref_as_role_and_player_originally_generated(game).0;

        let mut results = Vec::new();
        for (index, setup) in game.setups.clone().iter().enumerate() {
            let real_role = (index == game.setup as usize).then_some(real_role);
            results.push(Self::get_setup_result(game, setup, chosen_outline, real_role, confused));
        }
        AuditorResult(results)
    }

    /// `real_role` is the role the slot generated, if `setup` is the setup the game got.
    fn get_setup_result(game: &mut Game, setup: &Setup, chosen_outline: RoleOutlineReference, real_role: Option<Role>, confused: bool) -> Option<VecSet<Role>> {
        let mut all_possible_fake_roles = Self::possible_roles(setup, chosen_outline);
        if all_possible_fake_roles.len() <= 1 {
            return None;
        }
        all_possible_fake_roles.shuffle(&mut game.rng);

        let mut out = VecSet::new();

        // this check says dont put the real role in if either your confused OR if a recruiter messed with the role
        // We dont want an auditor seeing that a recruiter is in the game
        if !confused && let Some(role) = real_role && all_possible_fake_roles.contains(&role) {
            out.insert(role);
        }

        for role in all_possible_fake_roles.iter(){
            if out.count() >= Auditor::MAX_RESULT_COUNT || out.count() >= all_possible_fake_roles.len().saturating_sub(1) {break}
            out.insert(*role);
        }
        out.shuffle(&mut game.rng);

        Some(out)
    }
}
