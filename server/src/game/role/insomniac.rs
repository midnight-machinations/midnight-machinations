use serde::Serialize;

/// The first time an insomniac would get a cult role, they get a random town role instead.
/// See `RoleChanges::change_role`.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Insomniac;

#[partial_enum::variant]
impl Insomniac {}
