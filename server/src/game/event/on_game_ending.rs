use crate::{game::{
    event::EventData, game_conclusion::GameConclusion, Game, GameOverReason
}, vec_set::VecSet};

#[must_use = "Event must be invoked"]
pub struct OnGameEnding {
    pub(crate) conclusions: VecSet<GameConclusion>,
    pub(crate) reason: GameOverReason,
}

impl OnGameEnding{
    pub fn new(conclusions: VecSet<GameConclusion>, reason: GameOverReason) -> (Self, ()) {
        (Self {conclusions, reason}, ())
    }
}
impl EventData for OnGameEnding{
    type FoldValue = ();
    type Priority = ();
    fn listeners() -> Vec<super::EventListenerFunction<Self>> {vec![
        Game::on_game_ending,
    ]}
}