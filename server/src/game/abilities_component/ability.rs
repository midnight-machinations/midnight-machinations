use crate::game::abilities::{pawn_convert::PawnConvert, pitchfork::PitchforkAbility, role_abilities::RoleAbility, syndicate_gun::SyndicateGun, blowpipe::Blowpipe};

#[derive(Clone, Debug)]
pub enum Ability{
    Role(RoleAbility),
    Pitchfork(PitchforkAbility),
    SyndicateGun(SyndicateGun),
    Blowpipe(Blowpipe),
    PawnConvert(PawnConvert)
}
