use rand::seq::IndexedRandom;

use crate::game::abilities_component::ability::Ability;
use crate::game::abilities_component::ability_trait::AbilityTrait;
use crate::game::components::attack::night_attack::NightAttack;
use crate::vec_set::{self, VecSet};
use crate::game::prelude::*;

/// Held by a living player with a cult role. Each night except the first, its holder can poison a player.
#[derive(Default, Clone, Debug)]
pub struct Blowpipe {
    holder: Option<PlayerReference>
}

impl Blowpipe {
    fn set_holder(game: &mut Game, player: Option<PlayerReference>) {
        AbilityID::Blowpipe.set_ability(game, Some(Self{
            holder: player
        }));
        // Only the holder sees who holds it. Untag the old holder before changing viewers, so the new holder
        // isn't told who had it, then change viewers before tagging, so the old holder isn't told who has it now.
        let holder: VecSet<PlayerReference> = player.into_iter().collect();
        Tags::set_tagged(game, TagSetID::Blowpipe, &VecSet::new());
        Tags::set_viewers(game, TagSetID::Blowpipe, &holder);
        Tags::set_tagged(game, TagSetID::Blowpipe, &holder);
    }

    pub fn holder(game: &Game) -> Option<PlayerReference> {
        if let Some(Ability::Blowpipe(Blowpipe { holder })) = AbilityID::Blowpipe.get_ability(game) {
            *holder
        }else{
            None
        }
    }

    fn can_hold(game: &Game, player: PlayerReference) -> bool {
        player.alive(game) && Cult::has_cult_role(game, player)
    }

    fn possible_holders(game: &Game) -> Vec<PlayerReference> {
        PlayerReference::all_players(game)
            .filter(|p| Self::can_hold(game, *p))
            .collect()
    }

    /// If the blowpipe's holder can't hold it anymore, or nobody has it, give it to a random player who can.
    pub fn ensure_holder(game: &mut Game) {
        if Self::holder(game).is_some_and(|p| Self::can_hold(game, p)) {return}
        let holder = Self::possible_holders(game).choose(&mut game.rng).copied();
        Self::set_holder(game, holder);
    }

    pub fn on_game_start(game: &mut Game, _event: &OnGameStart, _fold: &mut (), _priority: ()) {
        Self::ensure_holder(game);
    }
}
impl AbilityTrait for Blowpipe {
    fn on_player_possessed(&self, game: &mut Game, _id: &AbilityID, event: &OnPlayerPossessed, fold: &mut OnMidnightFold, _priority: ()){
        if Some(event.possessed) != self.holder {
            return;
        }

        if Possession::possession_immune(&ControllerID::BlowpipeShoot) { return; }
        Possession::possess_controller(game, ControllerID::BlowpipeShoot, event.possessed, event.possessed_into);

        let holder = event.possessed;
        Visits::retain(fold, move |v|
            v.tag != VisitTag::Blowpipe || v.visitor != holder
        );

        let Some(PlayerListSelection(gun_target)) = ControllerID::BlowpipeShoot.get_player_list_selection(game) else {return};
        let Some(gun_target) = gun_target.first() else {return};

        Visits::add_visit(fold, Self::visit(holder, *gun_target));
    }

    fn on_visit_wardblocked(&self, _game: &mut Game, _id: &AbilityID, event: &OnVisitWardblocked, midnight_variables: &mut OnMidnightFold, _priority: ()){
        if event.visit.tag != VisitTag::Blowpipe {return};
        let visitor = event.visit.visitor;
        Visits::retain(midnight_variables, move |v|
            v.tag != VisitTag::Blowpipe || v.visitor != visitor
        );
    }
    fn on_player_roleblocked(&self, _game: &mut Game, _id: &AbilityID, event: &OnPlayerRoleblocked, midnight_variables: &mut OnMidnightFold, _priority: ()){
        if Some(event.player) != self.holder {return};
        let player = event.player;
        Visits::retain(midnight_variables, move |v|
            v.tag != VisitTag::Blowpipe || v.visitor != player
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
                let Some(holder) = self.holder else {return};

                // The blowpipe poisons at Poison priority.
                // Queued even without a target: possession can add the blowpipe's visit later
                QueuedAttacks::queue(midnight_variables, holder, VisitTag::Blowpipe, AttackEffect::Ability);

                let Some(PlayerListSelection(gun_target)) = ControllerID::BlowpipeShoot.get_player_list_selection(game) else {return};
                let Some(gun_target) = gun_target.first() else {return};

                Visits::add_visit(midnight_variables, Self::visit(holder, *gun_target));
            }
            OnMidnightPriority::Poison => {
                for (attacker, target) in Visits::into_iter(midnight_variables)
                    .with_tag(VisitTag::Blowpipe)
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
        if self.holder != Some(event.actor_ref) {return}
        if event.input.id() != ControllerID::BlowpipePass {return}

        let others: Vec<PlayerReference> = Self::possible_holders(game).into_iter()
            .filter(|p| *p != event.actor_ref)
            .collect();
        if let Some(target) = others.choose(&mut game.rng).copied() {
            Self::set_holder(game, Some(target));
        }
    }

    fn controller_parameters_map(&self, game: &Game, _id: &AbilityID) -> ControllerParametersMap {
        let Some(holder) = self.holder else {return ControllerParametersMap::default()};
        let can_pass = Self::possible_holders(game).into_iter().any(|p| p != holder);

        ControllerParametersMap::combine([
            ControllerParametersMap::builder(game)
                .id(ControllerID::BlowpipeShoot)
                .single_player_selection_typical(holder, true, true)
                .night_typical(holder)
                .add_grayed_out_condition(game.day_number() <= 1)
                .build_map(),
            ControllerParametersMap::builder(game)
                .id(ControllerID::BlowpipePass)
                .available_selection(AvailableUnitSelection)
                .add_grayed_out_condition(
                    !can_pass ||
                    Detained::is_detained(game, holder) ||
                    holder.ability_deactivated_from_death(game)
                )
                .dont_save()
                .allow_players(vec_set::vec_set![holder])
                .build_map()
        ])
    }
}
impl Blowpipe {
    fn visit(holder: PlayerReference, target: PlayerReference) -> Visit {
        Visit {
            visitor: holder,
            target,
            tag: VisitTag::Blowpipe,
            wardblock_immune: false,
            transport_immune: false,
            investigate_immune: false,
            indirect: false
        }
    }
}
impl From<Blowpipe> for Ability {
    fn from(state: Blowpipe) -> Self {
        Ability::Blowpipe(state)
    }
}
