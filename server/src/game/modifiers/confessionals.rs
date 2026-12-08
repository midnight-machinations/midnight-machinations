use serde::{Deserialize, Serialize};

use super::{ModifierStateImpl, ModifierID};

#[derive(Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize, Debug)]
pub struct Confessionals;

impl From<&Confessionals> for ModifierID{
    fn from(_: &Confessionals) -> Self {
        ModifierID::Confessionals
    }
}

impl ModifierStateImpl for Confessionals {}
