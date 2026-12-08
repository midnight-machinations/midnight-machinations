use crate::{game::{
    event::EventData, game_conclusion::GameConclusion, Game
}, vec_set::VecSet};

#[must_use = "Event must be invoked"]
pub struct OnGameEnding {
    pub(crate) conclusions: VecSet<GameConclusion>
}

impl OnGameEnding{
    pub fn new(conclusions: VecSet<GameConclusion>) -> (Self, ()) {
        (Self {conclusions}, ())
    }
}
impl EventData for OnGameEnding{
    type FoldValue = ();
    type Priority = ();
    fn listeners() -> Vec<super::EventListenerFunction<Self>> {vec![
        Game::on_game_ending,
    ]}
}