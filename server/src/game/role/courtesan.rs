use serde::Serialize;
use crate::game::prelude::*;
use crate::vec_set;

#[derive(Clone, Debug, Default, Serialize)]
pub struct Courtesan{
    previous: Vec<PlayerReference>
}

#[partial_enum::variant]
impl Courtesan {
    pub fn on_midnight(mut self, game: &mut Game, _id: &AbilityID, actor_ref: PlayerReference, midnight_variables: &mut OnMidnightFold, priority: OnMidnightPriority) {
        if priority != OnMidnightPriority::Roleblock {return;}
        let mut previous = Vec::new();
        for target in Visits::into_iter(midnight_variables).default_targets(actor_ref, Role::Courtesan){
            previous.push(target);
            target.roleblock(game, midnight_variables, true);
        }
        self.previous = previous;
        actor_ref.edit_role_ability_helper(game, self);
    }
    pub fn controller_parameters_map(self, game: &Game, actor_ref: PlayerReference) -> ControllerParametersMap {
        let available_players: vec_set::VecSet<PlayerReference> = PlayerReference::all_players(game)
            .filter(|p|
                p.alive(game) &&
                *p != actor_ref &&
                !self.previous.contains(p)
            )
            .collect();

        ControllerParametersMap::builder(game)
            .id(ControllerID::role(actor_ref, Role::Courtesan, 0))
            .available_selection(AvailableTwoPlayerOptionSelection {
                available_first_players: available_players.clone(),
                available_second_players: available_players,
                can_choose_duplicates: false,
                can_choose_none: true
            })
            .night_typical(actor_ref)
            .build_map()
    }
    pub fn create_visits_initialize_night(self, game: &Game, _id: &AbilityID, actor_ref: PlayerReference) -> Vec<Visit> {
        crate::game::role::common_role::convert_controller_selection_to_visits(
            game,
            actor_ref,
            ControllerID::role(actor_ref, Role::Courtesan, 0),
            false
        )
    }
    pub fn on_player_roleblocked(self, _game: &mut Game, _id: &AbilityID, _event: &OnPlayerRoleblocked, _fold: &mut OnMidnightFold, _priority: ()) {}
}
