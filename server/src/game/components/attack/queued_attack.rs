//! The night's list of attacks.
//!
//! An ability that attacks with a visit queues a [`QueuedAttack`] before
//! [`OnMidnightPriority::Bodyguard`]; it is not marked on the visit itself.
//! A queued attack belongs to a visit (its visitor and tag), so wherever
//! that visit ends up, after transports, bodyguards and possession, is
//! where the attack lands. If the visit is removed (roleblock, wardblock),
//! the attack does nothing.
//!
//! At [`OnMidnightPriority::Kill`], [`QueuedAttacks::on_midnight`] runs every
//! [`AttackEffect::Attack`] against the target of the first visit it belongs
//! to, and records the outcome. It runs before abilities' own Kill handlers,
//! so they can read the outcome with [`QueuedAttacks::outcome`] in the same
//! priority.
//!
//! Abilities that react to attacks (Engineer, Bodyguard) read this list.
use crate::game::{
    components::attack::night_attack::NightAttack,
    prelude::*,
};

#[derive(Clone, Debug)]
pub struct QueuedAttack {
    pub visitor: PlayerReference,
    pub visit_tag: VisitTag,
    pub effect: AttackEffect,
    outcome: Option<AttackOutcome>,
}

#[derive(Clone, Debug)]
pub enum AttackEffect {
    /// Run at Kill priority against the visit's target.
    Attack(NightAttack<GraveDeathCause>),
    /// The ability applies its own effect at its own priority (for example a
    /// conversion, a poison, or an attack that depends on other results).
    /// It still counts as an attack: Engineer traps and Bodyguards react to it.
    Ability,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AttackOutcome {
    pub target: PlayerReference,
    /// True if the attack pierced the target's defense.
    pub pierced: bool,
}

impl QueuedAttack {
    fn carried_by(&self, visit: &Visit) -> bool {
        self.visitor == visit.visitor && self.visit_tag == visit.tag
    }
}

pub struct QueuedAttacks;
impl QueuedAttacks {
    /// Queues an attack carried by the visit with this visitor and tag.
    /// Queue it before [`OnMidnightPriority::Bodyguard`] so Bodyguards can redirect it.
    pub fn queue(fold: &mut OnMidnightFold, visitor: PlayerReference, visit_tag: VisitTag, effect: AttackEffect) {
        fold.attacks_mut().push(QueuedAttack { visitor, visit_tag, effect, outcome: None });
    }
    /// Queues an attack carried by the default visit of `actor`'s `role` ability.
    pub fn queue_role(fold: &mut OnMidnightFold, actor: PlayerReference, role: Role, effect: AttackEffect) {
        Self::queue(
            fold,
            actor,
            VisitTag::Ability { ability: AbilityID::Role { role, player: actor }, id: 0 },
            effect
        );
    }

    pub fn iter(fold: &OnMidnightFold) -> impl Iterator<Item = &QueuedAttack> {
        fold.attacks().iter()
    }

    /// True if the visit carries an attack.
    pub fn is_attack(fold: &OnMidnightFold, visit: &Visit) -> bool {
        Self::iter(fold).any(|attack| attack.carried_by(visit))
    }

    /// The current visits that carry an attack.
    pub fn attacking_visits(fold: &OnMidnightFold) -> impl Iterator<Item = Visit> {
        Visits::into_iter(fold).filter(|visit| Self::is_attack(fold, visit))
    }

    /// A filter that matches visits carrying an attack queued so far. It owns its data,
    /// so it can be stored in the visit ledger (for example by [`Transport::transport`]).
    pub fn attacking_visit_filter(fold: &OnMidnightFold) -> impl Fn(&Visit) -> bool + Clone + Send + 'static {
        let keys: Vec<(PlayerReference, VisitTag)> = Self::iter(fold)
            .map(|attack| (attack.visitor, attack.visit_tag))
            .collect();
        move |visit| keys.contains(&(visit.visitor, visit.tag))
    }

    /// The outcome of the attack carried by this visitor and tag, once it has run at Kill priority.
    /// `None` if it has not run, or its visit was removed.
    pub fn outcome(fold: &OnMidnightFold, visitor: PlayerReference, visit_tag: VisitTag) -> Option<AttackOutcome> {
        Self::iter(fold)
            .filter(|attack| attack.visitor == visitor && attack.visit_tag == visit_tag)
            .find_map(|attack| attack.outcome)
    }
    pub fn role_outcome(fold: &OnMidnightFold, actor: PlayerReference, role: Role) -> Option<AttackOutcome> {
        Self::outcome(fold, actor, VisitTag::Ability { ability: AbilityID::Role { role, player: actor }, id: 0 })
    }

    pub fn on_midnight(game: &mut Game, _event: &OnMidnight, fold: &mut OnMidnightFold, priority: OnMidnightPriority) {
        if priority != OnMidnightPriority::Kill {return}

        for index in 0..fold.attacks().len() {
            let Some(attack) = fold.attacks().get(index).cloned() else {continue};
            let AttackEffect::Attack(night_attack) = &attack.effect else {continue};
            let Some(target) = Visits::into_iter(fold)
                .find(|visit| attack.carried_by(visit))
                .map(|visit| visit.target) else {continue};

            let pierced = night_attack.attack(game, fold, target);

            if let Some(queued) = fold.attacks_mut().get_mut(index) {
                queued.outcome = Some(AttackOutcome { target, pierced });
            }
        }
    }
}
