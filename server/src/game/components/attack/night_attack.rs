use std::ops::{Deref, DerefMut};

use crate::{game::prelude::*, vec_set::VecSet};


#[derive(Default, Clone, Debug)]
pub struct NightAttacks{
    attacks: Vec<NightAttack>
}
impl Deref for NightAttacks{
    type Target = Vec<NightAttack>;

    fn deref(&self) -> &Self::Target {
        &self.attacks
    }
}
impl DerefMut for NightAttacks{
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.attacks
    }
}
impl NightAttacks{
    fn resolve_attacks(game: &mut Game, fold: &mut OnMidnightFold){
        for attack in fold.attacks().attacks.clone() {
            attack.resolve_attack(game, fold);
        }
    }
    pub fn on_midnight(game: &mut Game, _event: &OnMidnight, midnight_variables: &mut OnMidnightFold, priority: OnMidnightPriority){
        if !matches!(priority, OnMidnightPriority::ResolveAttacks) {return}
        Self::resolve_attacks(game, midnight_variables);
    }
}




#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NightAttack<DC = GraveDeathCause, Defender = PlayerReference> {
    attackers: VecSet<PlayerReference>,
    defender: Defender,

    ability_tag: Option<AbilityID>,

    send_messages: bool,
    indirect: bool,

    attack_power: AttackPower,
    leave_calling_card: bool,
    grave_death_cause: DC
}

impl NightAttack<(), ()> {
    pub fn new() -> Self {
        NightAttack {
            send_messages: true,
            indirect: false,
            attackers: VecSet::new(),
            ability_tag: None,
            defender: (),
            attack_power: AttackPower::default(),
            leave_calling_card: false,
            grave_death_cause: (),
        }
    }
}

impl<G, D> NightAttack<G, D> {
    pub fn hide_messages(mut self) -> Self {
        self.send_messages = false;
        self
    }
    pub fn set_attackers(mut self, attackers: impl IntoIterator<Item = PlayerReference>) -> Self {
        self.attackers = attackers.into_iter().collect();
        self
    }
    pub fn set_ability_tag(mut self, ability_tag: AbilityID) -> Self {
        self.ability_tag = Some(ability_tag);
        self
    }
    pub fn power(mut self, attack_power: AttackPower) -> Self {
        self.attack_power = attack_power;
        self
    }
    pub fn leave_calling_card(mut self) -> Self {
        self.leave_calling_card = true;
        self
    }
    pub fn set_indirect(mut self, indirect: bool) -> Self {
        self.indirect = indirect;
        self
    }

    pub fn attackers(&self) -> &VecSet<PlayerReference> {
        &self.attackers
    }
    pub fn defender_mut(&mut self) -> &mut D {
        &mut self.defender
    }
    pub fn ability_tag(&self) -> Option<AbilityID> {
        self.ability_tag
    }
    pub fn indirect(&self) -> bool {
        self.indirect
    }
}

impl<D> NightAttack<(), D> {
    pub fn set_grave_killer(self, grave_killer: impl Into<GraveDeathCause>) -> NightAttack<GraveDeathCause, D> {
        NightAttack {
            send_messages: self.send_messages,
            defender: self.defender,
            attackers: self.attackers,
            indirect: self.indirect,
            ability_tag: self.ability_tag,
            attack_power: self.attack_power,
            leave_calling_card: self.leave_calling_card,
            grave_death_cause: grave_killer.into(),
        }
    }
}
impl<G> NightAttack<G, ()> {
    pub fn set_defender(self, defender: PlayerReference) -> NightAttack<G, PlayerReference> {
        NightAttack {
            send_messages: self.send_messages,
            defender,
            attackers: self.attackers,
            ability_tag: self.ability_tag,
            indirect: self.indirect,
            attack_power: self.attack_power,
            leave_calling_card: self.leave_calling_card,
            grave_death_cause: self.grave_death_cause,
        }
    }
}

impl NightAttack {
    /// Defender is used as rampage target
    pub fn rampage(self, game: &mut Game, fold: &mut OnMidnightFold, filter_visit: impl FnMut(&Visit) -> bool) {
        Visits::into_iter(fold)
            .filter(filter_visit)
            .with_target(self.defender)
            .with_direct()
            .map_visitor()
            .for_each(|p|{
                NightAttack {
                    send_messages: self.send_messages,
                    attackers: self.attackers.clone(),
                    attack_power: self.attack_power,
                    ability_tag: self.ability_tag,
                    indirect: self.indirect,
                    leave_calling_card: self.leave_calling_card,
                    grave_death_cause: self.grave_death_cause.clone(),
                    defender: p
                }.declare_attack(game, fold);
            });
    }
    pub fn declare_attack(self, game: &mut Game, fold: &mut OnMidnightFold) {
        fold.attacks_mut().push(self.clone());
        (&OnNightAttackDeclare{attack: self.clone()}, fold).invoke(game);
    }
    //returns true if attack pierced defense
    pub fn resolve_attack(self, game: &mut Game, fold: &mut OnMidnightFold){
        self.defender.set_night_attacked(fold, true);
        if self.defense_check(game, fold) {
            (OnNightAttackResolve{attack: self, pierced: false}, ()).as_invokable().invoke(game);
            return;
        }

        self.defender.push_night_grave_killers(fold, self.grave_death_cause.clone());

        if self.leave_calling_card {
            for attacker in self.attackers.iter() {
                if let Some(note) = attacker.calling_card(game) {
                    self.defender.push_night_grave_calling_cards(fold, note.clone());
                }
            }
        }

        if !self.defender.alive(game) {
            (OnNightAttackResolve{attack: self, pierced: true}, ()).as_invokable().invoke(game);
            return
        }

        self.defender.set_night_died(fold, true);

        (OnNightAttackResolve{attack: self, pierced: true}, ()).as_invokable().invoke(game);
    }

    fn defense_check(
        &self,
        game: &mut Game,
        fold: &mut OnMidnightFold
    )->bool{
        let blocked = self.defender.night_defense(game, fold).can_block(self.attack_power);
        if !self.send_messages {return blocked};

        if blocked {
            self.defender.push_night_message(fold, ChatMessageVariant::YouSurvivedAttack);
            for attacker in self.attackers.iter() {
                attacker.push_night_message(fold, ChatMessageVariant::SomeoneSurvivedYourAttack);
            }
        }else{
            self.defender.push_night_message(fold, ChatMessageVariant::YouWereAttacked);
            for attacker in self.attackers.iter() {
                attacker.push_night_message(fold, ChatMessageVariant::YouAttackedSomeone);
            }
        }
        blocked
    }

    pub fn defender(&self) -> PlayerReference {
        self.defender
    }
}