use serde::Serialize;

#[derive(Clone, Debug, Serialize, Default)]
pub struct Lackey;

pub type ClientRoleState = Lackey;

#[partial_enum::variant]
impl Lackey {}
