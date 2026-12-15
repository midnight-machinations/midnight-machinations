
use crate::game::{event::EventData, prelude::*};

pub struct OnNightAttackDeclare{
    pub attack: NightAttack,
}
impl EventData for OnNightAttackDeclare{
    type FoldValue = OnMidnightFold;
    type Priority = ();

    fn listeners() -> Vec<super::EventListenerFunction<Self>> {
        vec![
            Abilities::on_night_attack_declare
        ]
    }
}