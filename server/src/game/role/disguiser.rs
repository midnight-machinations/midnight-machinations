use serde::Serialize;
use crate::game::prelude::*;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Disguiser{
    pub last_role_selection: Role
}
impl Default for Disguiser {
    fn default() -> Self {
        Self { last_role_selection: Role::Disguiser }
    }
}
pub(super) const MAXIMUM_COUNT: Option<u8> = Some(1);
pub(super) const DEFENSE: DefensePower = DefensePower::None;

impl RoleStateTrait for Disguiser {
    type ClientAbilityState = Disguiser;
    fn on_midnight(mut self, game: &mut Game, id: &AbilityID, actor_ref: PlayerReference, midnight_variables: &mut OnMidnightFold, priority: OnMidnightPriority) {
        if priority != OnMidnightPriority::Deception {return}

        let Some(appeared_visit_player) = Visits::default_target(midnight_variables, actor_ref, Role::Disguiser) else {return};
        
        self.last_role_selection = Self::disguised_role(&self, game, actor_ref);

        appeared_visit_player.set_night_appeared_visits(midnight_variables, true);
        let new_appeared_visits = Visits::into_iter(midnight_variables)
            .with_visitor(actor_ref)
            .with_tag(VisitTag::Ability { ability: *id, id: 1 })
            .map(|v|Visit::new_appeared(appeared_visit_player, v.target))
            .collect::<Vec<_>>()
            .into_iter();
        
        Visits::add_visits(midnight_variables, new_appeared_visits);

        actor_ref.edit_role_ability_helper(game, self);
    }
    fn create_visits_initialize_night(self, game: &Game, id: &AbilityID, actor_ref: PlayerReference) -> Vec<Visit> {
        crate::game::role::common_role::convert_controller_selection_to_visits(
            game,
            actor_ref,
            ControllerID::role(actor_ref, Role::Disguiser, 0),
            false,
        ).into_iter().chain(
            crate::game::role::common_role::convert_controller_selection_to_visits_visit_tag(
                game,
                actor_ref,
                ControllerID::role(actor_ref, Role::Disguiser, 1),
                false,
                VisitTag::Ability { ability: *id, id: 1 }
            ).into_iter().map(|mut v|{v.indirect=true; v.wardblock_immune=true; v.investigate_immune=true; v})
        ).collect()
    }
    fn controller_parameters_map(self, game: &Game, actor_ref: PlayerReference) -> ControllerParametersMap {
        ControllerParametersMap::combine([
            //player to give appeared visits
            ControllerParametersMap::builder(game)
                .id(ControllerID::role(actor_ref, Role::Disguiser, 0))
                .available_selection(AvailablePlayerListSelection {
                    available_players: PlayerReference::all_players(game)
                        .filter(|p|p.alive(game))
                        .filter(|player|*player == actor_ref || InsiderGroupID::in_same_group(game, actor_ref, *player))
                        .collect(),
                    can_choose_duplicates: false,
                    max_players: Some(1),
                    min_players: None,
                })
                .night_typical(actor_ref)
                .build_map(),
            
            //appeared visits
            ControllerParametersMap::builder(game)
                .id(ControllerID::role(actor_ref, Role::Disguiser, 1))
                .available_selection(AvailablePlayerListSelection {
                    available_players: PlayerReference::all_players(game).collect(),
                    can_choose_duplicates: false,
                    max_players: None,
                    min_players: None
                })
                .night_typical(actor_ref)
                .add_grayed_out_condition(
                    // Framed player is not selected
                    ControllerID::role(actor_ref, Role::Disguiser, 0)
                        .get_player_list_selection(game)
                        .is_none_or(|selection| selection.0.is_empty())
                )
                .allow_players(
                    ControllerID::role(actor_ref, Role::Disguiser, 0)
                        .get_player_list_selection(game)
                        .and_then(|p|p.0.first().copied())
                )
                .build_map(),

            //disguise
            ControllerParametersMap::builder(game)
                .id(ControllerID::role(actor_ref, Role::Disguiser, 2))
                .single_role_selection_typical(game, |_|true)
                .default_selection(RoleListSelection(vec![self.last_role_selection]))
                .add_grayed_out_condition(actor_ref.ability_deactivated_from_death(game))
                .allow_players([actor_ref])
                .build_map()
        ])
    }
    fn on_grave_added(self, game: &mut Game, actor_ref: PlayerReference, grave: GraveReference) {
        if BlockedComponent::blocked(game, actor_ref) {return;}
        let grave_ref = grave;
        
        if actor_ref == grave.deref(game).player && actor_ref.alive(game) {
            let mut grave = grave_ref.deref(game).clone();
            *grave_ref.deref_mut(game) = match grave.information {
                GraveInformation::Normal{role: _, alibi: will, death_causes, calling_cards} => {
                    grave.information = GraveInformation::Normal{
                        role: Self::disguised_role(&self, game, actor_ref),
                        alibi: will,
                        death_causes,
                        calling_cards
                    };
                    grave
                },
                _ => grave
            };
        }
    }
    fn default_revealed_groups(self) -> crate::vec_set::VecSet<crate::game::components::insider_group::InsiderGroupID> {
        vec![
            crate::game::components::insider_group::InsiderGroupID::Mafia
        ].into_iter().collect()
    }
}

impl Disguiser{
    fn disguised_role(&self, game: &Game, actor_ref: PlayerReference)->Role{
        if let Some(role) = ControllerID::role(actor_ref, Role::Disguiser, 2)
            .get_role_list_selection(game)
            .and_then(|selection| selection.0.first().copied())
        {
            role
        }else{
            Role::Disguiser
        }
    }
}