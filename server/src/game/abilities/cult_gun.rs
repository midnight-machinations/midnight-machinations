use rand::seq::IndexedRandom;

use crate::game::abilities_component::ability::Ability;
use crate::game::abilities_component::ability_trait::AbilityTrait;
use crate::game::components::attack::night_attack::NightAttack;
use crate::vec_set::{self, VecSet};
use crate::game::prelude::*;

/// Held by a living player with a cult role. Each night except the first, its holder can poison a player.
#[derive(Default, Clone, Debug)]
pub struct CultGun {
    player_with_gun: Option<PlayerReference>
}

impl CultGun {
    fn set_holder(game: &mut Game, player: Option<PlayerReference>) {
        AbilityID::CultGun.set_ability(game, Some(Self{
            player_with_gun: player
        }));
        // Update viewers first, so a former holder who lost their cult role isn't told who the new holder is.
        Self::update_tag_viewers(game);
        Tags::set_tagged(game, TagSetID::CultGun, &player.into_iter().collect());
    }

    pub fn player_with_gun(game: &Game) -> Option<PlayerReference> {
        if let Some(Ability::CultGun(CultGun { player_with_gun })) = AbilityID::CultGun.get_ability(game) {
            *player_with_gun
        }else{
            None
        }
    }

    fn can_hold_gun(game: &Game, player: PlayerReference) -> bool {
        player.alive(game) && Cult::has_cult_role(game, player)
    }

    fn possible_holders(game: &Game) -> Vec<PlayerReference> {
        PlayerReference::all_players(game)
            .filter(|p| Self::can_hold_gun(game, *p))
            .collect()
    }

    fn update_tag_viewers(game: &mut Game) {
        let viewers: VecSet<PlayerReference> = Self::possible_holders(game).into_iter().collect();
        Tags::set_viewers(game, TagSetID::CultGun, &viewers);
    }

    /// If the gun's holder can't hold it anymore, or nobody has it, give it to a random player who can.
    pub fn ensure_holder(game: &mut Game) {
        if Self::player_with_gun(game).is_some_and(|p| Self::can_hold_gun(game, p)) {
            Self::update_tag_viewers(game);
            return;
        }
        let holder = Self::possible_holders(game).choose(&mut game.rng).copied();
        if holder != Self::player_with_gun(game) || holder.is_none() {
            Self::set_holder(game, holder);
        }
    }

    pub fn on_game_start(game: &mut Game, _event: &OnGameStart, _fold: &mut (), _priority: ()) {
        Self::ensure_holder(game);
    }
}
impl AbilityTrait for CultGun {
    fn on_player_possessed(&self, game: &mut Game, _id: &AbilityID, event: &OnPlayerPossessed, fold: &mut OnMidnightFold, _priority: ()){
        if Some(event.possessed) != self.player_with_gun {
            return;
        }

        if Possession::possession_immune(&ControllerID::CultGunShoot) { return; }
        Possession::possess_controller(game, ControllerID::CultGunShoot, event.possessed, event.possessed_into);

        let player_with_gun = self.player_with_gun;
        Visits::retain(fold, move |v|
            v.tag != VisitTag::CultGun || Some(v.visitor) != player_with_gun
        );

        let Some(player_with_gun) = self.player_with_gun else {return};

        let Some(PlayerListSelection(gun_target)) = ControllerID::CultGunShoot.get_player_list_selection(game) else {return};
        let Some(gun_target) = gun_target.first() else {return};

        Visits::add_visit(fold, Self::visit(player_with_gun, *gun_target));
    }

    fn on_visit_wardblocked(&self, _game: &mut Game, _id: &AbilityID, event: &OnVisitWardblocked, midnight_variables: &mut OnMidnightFold, _priority: ()){
        if event.visit.tag != VisitTag::CultGun {return};
        let visitor = event.visit.visitor;
        Visits::retain(midnight_variables, move |v|
            v.tag != VisitTag::CultGun || v.visitor != visitor
        );
    }
    fn on_player_roleblocked(&self, _game: &mut Game, _id: &AbilityID, event: &OnPlayerRoleblocked, midnight_variables: &mut OnMidnightFold, _priority: ()){
        if Some(event.player) != self.player_with_gun {return};
        let player = event.player;
        Visits::retain(midnight_variables, move |v|
            v.tag != VisitTag::CultGun || v.visitor != player
        );
    }

    fn on_any_death(&self, game: &mut Game, _id: &AbilityID, _event: &OnAnyDeath, _fold: &mut (), _priority: ())  {
        Self::ensure_holder(game);
    }
    fn on_role_switch(&self, game: &mut Game, _id: &AbilityID, _event: &OnRoleSwitch, _fold: &mut (), _priority: ()) {
        Self::ensure_holder(game);
    }
    fn on_midnight(&self, game: &mut Game, _id: &AbilityID, _event: &OnMidnight, midnight_variables: &mut OnMidnightFold, priority: OnMidnightPriority) {
        if game.day_number() <= 1 {return}
        match priority {
            OnMidnightPriority::TopPriority => {
                let Some(player_with_gun) = self.player_with_gun else {return};

                let Some(PlayerListSelection(gun_target)) = ControllerID::CultGunShoot.get_player_list_selection(game) else {return};
                let Some(gun_target) = gun_target.first() else {return};

                Visits::add_visit(midnight_variables, Self::visit(player_with_gun, *gun_target));
            }
            OnMidnightPriority::Poison => {
                for (attacker, target) in Visits::into_iter(midnight_variables)
                    .with_tag(VisitTag::CultGun)
                    .map(|visit| (visit.visitor, visit.target))
                {
                    Poison::poison_player(game, midnight_variables, target,
                        NightAttack::new()
                            .attackers([attacker])
                            .grave_killer(RoleSet::Cult),
                        PoisonAlert::Alert,
                    );
                }
            }
            _ => {}
        }
    }
    fn on_validated_ability_input_received(&self, game: &mut Game, _id: &AbilityID, event: &OnValidatedControllerInputReceived, _fold: &mut (), _priority: ()) {
        if self.player_with_gun != Some(event.actor_ref) {return}
        if event.input.id() != ControllerID::CultGunPass {return}

        let others: Vec<PlayerReference> = Self::possible_holders(game).into_iter()
            .filter(|p| *p != event.actor_ref)
            .collect();
        if let Some(target) = others.choose(&mut game.rng).copied() {
            Self::set_holder(game, Some(target));
        }
    }

    fn controller_parameters_map(&self, game: &Game, _id: &AbilityID) -> ControllerParametersMap {
        let Some(player_with_gun) = self.player_with_gun else {return ControllerParametersMap::default()};
        let can_pass = Self::possible_holders(game).into_iter().any(|p| p != player_with_gun);

        ControllerParametersMap::combine([
            ControllerParametersMap::builder(game)
                .id(ControllerID::CultGunShoot)
                .single_player_selection_typical(player_with_gun, true, true)
                .night_typical(player_with_gun)
                .add_grayed_out_condition(game.day_number() <= 1)
                .build_map(),
            ControllerParametersMap::builder(game)
                .id(ControllerID::CultGunPass)
                .available_selection(AvailableUnitSelection)
                .add_grayed_out_condition(
                    !can_pass ||
                    Detained::is_detained(game, player_with_gun) ||
                    player_with_gun.ability_deactivated_from_death(game)
                )
                .dont_save()
                .allow_players(vec_set::vec_set![player_with_gun])
                .build_map()
        ])
    }
}
impl CultGun {
    fn visit(player_with_gun: PlayerReference, target: PlayerReference) -> Visit {
        Visit {
            visitor: player_with_gun,
            target,
            tag: VisitTag::CultGun,
            attack: true,
            wardblock_immune: false,
            transport_immune: false,
            investigate_immune: false,
            indirect: false
        }
    }
}
impl From<CultGun> for Ability {
    fn from(state: CultGun) -> Self {
        Ability::CultGun(state)
    }
}
