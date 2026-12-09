use serde::Serialize;
use crate::game::prelude::*;

/// The first time an insomniac would get a cult role, they get a random town role instead.
/// See `RoleChanges::change_role`.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Insomniac;


pub(super) const MAXIMUM_COUNT: Option<u8> = None;
pub(super) const DEFENSE: DefensePower = DefensePower::None;

impl RoleStateTrait for Insomniac {
    type ClientAbilityState = Insomniac;
}
