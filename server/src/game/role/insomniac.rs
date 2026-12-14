use serde::Serialize;

/// The first time an insomniac would be educated, they're educated into a random town common role instead.
/// Changes to only their role don't count. See `RoleChanges::educate`.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Insomniac;

#[partial_enum::variant]
impl Insomniac {}
