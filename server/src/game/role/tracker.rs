use rand::prelude::SliceRandom;
use serde::Serialize;
use crate::game::prelude::*;

#[derive(Clone, Serialize, Debug, Default)]
pub struct Tracker;

#[partial_enum::variant]
impl Tracker {
    pub fn on_midnight(self, game: &mut Game, _id: &AbilityID, actor_ref: PlayerReference, midnight_variables: &mut OnMidnightFold, priority: OnMidnightPriority) {
        if priority != OnMidnightPriority::Investigative {return;}

        let Some(target) = Visits::default_target(midnight_variables, actor_ref, Role::Tracker) else {return};
            
        let mut players: Vec<PlayerReference> = target.tracker_seen_players(midnight_variables).collect();
        players.shuffle(&mut game.rng);
        
        actor_ref.push_night_message(midnight_variables, ChatMessageVariant::TrackerResult { players });
        
    }
    pub fn controller_parameters_map(self, game: &Game, actor_ref: PlayerReference) -> ControllerParametersMap {
        ControllerParametersMap::builder(game)
            .id(ControllerID::role(actor_ref, Role::Tracker, 0))
            .single_player_selection_typical(actor_ref, false, true)
            .night_typical(actor_ref)
            
            .build_map()
    }
    pub fn create_visits_initialize_night(self, game: &Game, _id: &AbilityID, actor_ref: PlayerReference) -> Vec<Visit> {
        crate::game::role::common_role::convert_controller_selection_to_visits(
            game,
            actor_ref,
            ControllerID::role(actor_ref, Role::Tracker, 0),
            false
        )
    }
}