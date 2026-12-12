use serde::Serialize;
use crate::game::prelude::*;
use crate::vec_set::VecSet;

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SantaClaus {
    pub charges_remaining: u8,
}


pub(super) const MAXIMUM_COUNT: Option<u8> = Some(1);
pub(super) const DEFENSE: DefensePower = DefensePower::None;

impl RoleStateTrait for SantaClaus {
    type ClientAbilityState = SantaClaus;
    fn new_state(game: &mut Game) -> Self {
        Self {
            charges_remaining: game.num_players() / 2,
        }
    }
    fn on_midnight(self, game: &mut Game, _id: &AbilityID, actor_ref: PlayerReference, midnight_variables: &mut OnMidnightFold, priority: OnMidnightPriority) {
        if priority != OnMidnightPriority::Convert { return }
        if self.charges_remaining == 0 { return }

        let Some(target_ref) = Visits::default_target(midnight_variables, actor_ref, Role::SantaClaus) else { return };

        let WinCondition::GameConclusionReached { mut win_if_any } = target_ref.win_condition(game).clone() else {
            actor_ref.push_night_message(midnight_variables, ChatMessageVariant::YourConvertFailed);
            return
        };

        if
            !AttackPower::ArmorPiercing.can_pierce(target_ref.night_defense(game, midnight_variables)) ||
            !get_eligible_players(game, actor_ref).contains(&target_ref)
        {
            actor_ref.push_night_message(midnight_variables, ChatMessageVariant::YourConvertFailed);
            return
        }

        win_if_any.insert(GameConclusion::NiceList);
        target_ref.set_win_condition(game, WinCondition::GameConclusionReached { win_if_any });

        actor_ref.push_night_message(midnight_variables,
            ChatMessageVariant::TargetHasRole { role: target_ref.role(game) }
        );

        actor_ref.edit_role_ability_helper(game, Self {
            charges_remaining: self.charges_remaining.saturating_sub(1),
        });
    }
    fn controller_parameters_map(self, game: &Game, actor_ref: PlayerReference) -> super::ControllerParametersMap {
        ControllerParametersMap::builder(game)
            .id(ControllerID::role(actor_ref, Role::SantaClaus, 0))
            .available_selection(AvailablePlayerListSelection {
                available_players: get_selectable_players(game, actor_ref),
                can_choose_duplicates: false,
                max_players: Some(1),
                min_players: None
            })
            .night_typical(actor_ref)
            .add_grayed_out_condition(self.charges_remaining == 0)
            .build_map()
    }
    fn create_visits_initialize_night(self, game: &Game, _id: &AbilityID, actor_ref: PlayerReference) -> Vec<Visit> {
        crate::game::role::common_role::convert_controller_selection_to_visits(
            game,
            actor_ref,
            ControllerID::role(actor_ref, Role::SantaClaus, 0),
            true,
        )
    }
    fn default_win_condition(self) -> WinCondition where super::RoleState: From<Self> {
        WinCondition::GameConclusionReached { win_if_any: vec![GameConclusion::NiceList].into_iter().collect() }
    }
}

fn get_selectable_players(game: &Game, actor_ref: PlayerReference) -> VecSet<PlayerReference> {
    PlayerReference::all_players(game)
        .filter(|&p|
            actor_ref != p &&
            p.alive(game)
        )
        .collect()
}

fn get_eligible_players(game: &Game, actor_ref: PlayerReference) -> VecSet<PlayerReference> {
    PlayerReference::all_players(game)
        .filter(|&p|
            actor_ref != p &&
            p.alive(game) &&
            !get_nice_listers(game).contains(&p)
        )
        .collect()
}

pub fn get_nice_listers(game: &Game) -> Vec<PlayerReference> {
    PlayerReference::all_players(game)
        .filter(|player|
            player.win_condition(game)
                .win_if_any_conclusions()
                .is_some_and(|states| states.contains(&GameConclusion::NiceList))
        ).collect()
}
