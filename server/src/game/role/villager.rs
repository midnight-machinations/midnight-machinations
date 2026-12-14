use serde::Serialize;

#[derive(Clone, Debug, Serialize, Default)]
pub struct Villager;

pub type ClientRoleState = Villager;

#[partial_enum::variant]
impl Villager {}

