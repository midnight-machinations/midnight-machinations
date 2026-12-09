use serde::Serialize;
use crate::game::prelude::*;


pub(super) const MAXIMUM_COUNT: Option<u8> = None;
pub(super) const DEFENSE: DefensePower = DefensePower::None;

#[derive(Clone, Debug, Serialize, Default)]
pub struct PotionMaster;

impl RoleStateTrait for PotionMaster {
    type ClientAbilityState = PotionMaster;
    fn on_midnight(self, game: &mut Game, _id: &AbilityID, actor_ref: PlayerReference, midnight_variables: &mut OnMidnightFold, priority: OnMidnightPriority) {
        match (priority, Self::potion_selection(game, actor_ref)) {
            (OnMidnightPriority::Investigative, PotionType::Reveal) => {
                if actor_ref.night_blocked(midnight_variables) {return}
                let counts = GameConclusion::all().into_iter()
                    .filter_map(|conclusion| {
                        let count = PlayerReference::all_players(game)
                            .filter(|p| p.alive(game) && p.win_condition(game).is_loyalist_for(conclusion))
                            .count();
                        let count = u8::try_from(count).unwrap_or(u8::MAX);
                        (count > 0).then_some((conclusion, count))
                    })
                    .collect();
                actor_ref.push_night_message(midnight_variables, ChatMessageVariant::PotionMasterLoyalists { counts });
            },
            (OnMidnightPriority::Heal, PotionType::Protect) => {
                let Some(target) = Visits::default_target(midnight_variables, actor_ref, Role::PotionMaster) else {return};
                actor_ref.guard_player(game, midnight_variables, target);
            },
            (OnMidnightPriority::Roleblock, PotionType::Roleblock) => {
                let Some(target) = Visits::default_target(midnight_variables, actor_ref, Role::PotionMaster) else {return};
                target.roleblock(game, midnight_variables, true);
            },
            _ => {}
        }
    }
    fn controller_parameters_map(self, game: &Game, actor_ref: PlayerReference) -> ControllerParametersMap {
        let selection = Self::potion_selection(game, actor_ref);

        let mut ctrl = ControllerParametersMap::builder(game)
            .id(ControllerID::role(actor_ref, Role::PotionMaster, 0))
            .available_selection(AvailableIntegerSelection { min: 0, max: 3 })
            .default_selection(IntegerSelection::from(i8::from(selection)))
            .allow_players([actor_ref])
            .night_typical(actor_ref)
            .build_map();

        if matches!(selection, PotionType::Protect | PotionType::Roleblock) {
            ctrl.combine_overwrite(
                ControllerParametersMap::builder(game)
                    .id(ControllerID::role(actor_ref, Role::PotionMaster, 1))
                    .single_player_selection_typical(actor_ref, false, true)
                    .night_typical(actor_ref)
                    .build_map()
            );
        }
        ctrl
    }
    fn create_visits_initialize_night(self, game: &Game, _id: &AbilityID, actor_ref: PlayerReference) -> Vec<Visit> {
        if !matches!(Self::potion_selection(game, actor_ref), PotionType::Protect | PotionType::Roleblock) {
            return Vec::new();
        }
        common_role::convert_controller_selection_to_visits(
            game,
            actor_ref,
            ControllerID::role(actor_ref, Role::PotionMaster, 1),
            false
        )
    }
}
impl PotionMaster {
    fn potion_selection(game: &Game, actor_ref: PlayerReference) -> PotionType {
        ControllerID::role(actor_ref, Role::PotionMaster, 0)
            .get_integer_selection(game)
            .map_or(PotionType::None, |selection| PotionType::from(selection.0))
    }
}

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
enum PotionType {
    None,
    Reveal,
    Protect,
    Roleblock,
}
impl From<PotionType> for i8 {
    fn from(v: PotionType) -> i8 {
        match v {
            PotionType::None => 0,
            PotionType::Reveal => 1,
            PotionType::Protect => 2,
            PotionType::Roleblock => 3,
        }
    }
}
impl From<i8> for PotionType {
    fn from(v: i8) -> PotionType {
        match v {
            1 => PotionType::Reveal,
            2 => PotionType::Protect,
            3 => PotionType::Roleblock,
            _ => PotionType::None,
        }
    }
}
