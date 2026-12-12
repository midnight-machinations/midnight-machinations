use serde::Serialize;

#[derive(Debug, Clone, Serialize, Default)]
pub struct Goon;

#[partial_enum::variant]
impl Goon {
     pub fn default_revealed_groups(self) -> crate::vec_set::VecSet<crate::game::components::insider_group::InsiderGroupID> {
        vec![
            crate::game::components::insider_group::InsiderGroupID::Mafia
        ].into_iter().collect()
    }
}