use crate::game::{
    abilities::cult_gun::CultGun,
    components::{
        enfranchise::EnfranchiseComponent, forfeit_vote::ForfeitNominationVote, mafia::Mafia
    }, event::EventData, modifiers::ModifierSettings,
};

#[must_use = "Event must be invoked"]
pub struct OnGameStart;
impl OnGameStart{
    pub fn new()->(Self, ()){(Self, ())}
}
impl EventData for OnGameStart{
    type FoldValue = ();
    type Priority = ();
    fn listeners() -> Vec<super::EventListenerFunction<Self>> {vec![
        ModifierSettings::on_game_start,
        Mafia::on_game_start,
        CultGun::on_game_start,
        EnfranchiseComponent::on_game_start,
        ForfeitNominationVote::on_game_start,
    ]}
}