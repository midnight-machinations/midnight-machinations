
use crate::game::{event::EventData, prelude::*};

pub struct OnNightAttackResolve{
    pub attack: NightAttack,
    pub pierced: bool,
}
impl EventData for OnNightAttackResolve{
    type FoldValue = ();
    type Priority = ();

    fn listeners() -> Vec<super::EventListenerFunction<Self>> {
        vec![
            Abilities::on_night_attack_resolve
        ]
    }
}