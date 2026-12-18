use std::time::Duration;

use rand::Rng;
use serde::{Serialize, Deserialize};

use vec1::{Vec1, vec1};

use crate::{game::modifiers::{ModifierSettings}, vec_set::VecSet};

use super::{phase::PhaseType, role::Role, role_list::{RoleList, RoleOutline}};

pub type SetupIndex = u8;

/// Every setup needs a `SetupIndex`.
pub const MAX_SETUPS: usize = SetupIndex::MAX as usize + 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Setup {
    #[serde(default = "default_weight")]
    pub weight: u32,
    pub role_list: RoleList,
    pub phase_times: PhaseTimeSettings,
    pub enabled_roles: VecSet<Role>,
    #[serde(rename = "modifierSettings")]
    pub modifiers: ModifierSettings,
}
fn default_weight() -> u32 { 1 }
impl Default for Setup {
    fn default() -> Self {
        Self {
            weight: default_weight(),
            role_list: RoleList::default(),
            phase_times: PhaseTimeSettings::default(),
            enabled_roles: VecSet::default(),
            modifiers: ModifierSettings::default(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Settings{
    pub voice_enabled: bool,
    pub random_seed: Option<u64>,
    pub setups: Vec1<Setup>,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            voice_enabled: true,
            random_seed: None,
            setups: vec1![Setup::default()],
        }
    }
}
impl Settings {
    pub fn choose_setup_by_weight(&self, rng: &mut impl Rng) -> SetupIndex {
        let total: u64 = self.setups.iter().map(|s| u64::from(s.weight)).sum();
        let index = if total == 0 {
            rng.random_range(0..self.setups.len())
        } else {
            let mut roll = rng.random_range(0..total);
            self.setups.iter().position(|setup| {
                let weight = u64::from(setup.weight);
                if roll < weight { true } else { roll = roll.saturating_sub(weight); false }
            }).unwrap_or(0)
        };
        SetupIndex::try_from(index).unwrap_or(0)
    }
    pub fn setup(&self, index: SetupIndex) -> Option<&Setup> {
        self.setups.get(index as usize)
    }
    pub fn setup_mut(&mut self, index: SetupIndex) -> Option<&mut Setup> {
        self.setups.get_mut(index as usize)
    }
    pub fn set_every_role_list_length(&mut self, outline_count: usize) {
        for setup in self.setups.iter_mut() {
            setup.role_list.0.resize(outline_count, RoleOutline::default());
        }
    }
    /// Players don't know which setup the game got, so anything they can see should use this, not the chosen setup's enabled roles.
    pub fn role_enabled_in_any_setup(&self, role: &Role) -> bool {
        self.setups.iter().any(|setup| setup.enabled_roles.contains(role))
    }
    /// Players don't know which setup the game got, so anything they can see should use this, not the chosen setup's enabled roles.
    pub fn roles_enabled_in_any_setup(&self) -> VecSet<Role> {
        self.setups.iter().flat_map(|setup| setup.enabled_roles.iter().copied()).collect()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PhaseTimeSettings{
    pub briefing: u16,
    pub obituary: u16,
    pub discussion: u16,
    pub nomination: u16,
    pub testimony: u16,
    pub judgement: u16,
    pub final_words: u16,
    pub adjournment: u16,
    pub dusk: u16,
    pub night: u16,
}
impl PhaseTimeSettings {
    pub fn get_time_for(&self, phase: PhaseType) -> Option<Duration> {
        match phase {
            PhaseType::Briefing => Some(Duration::from_secs(self.briefing as u64)),
            PhaseType::Discussion => Some(Duration::from_secs(self.discussion as u64)),
            PhaseType::FinalWords => Some(Duration::from_secs(self.final_words as u64)),
            PhaseType::Dusk => Some(Duration::from_secs(self.dusk as u64)),
            PhaseType::Judgement => Some(Duration::from_secs(self.judgement as u64)),
            PhaseType::Obituary => Some(Duration::from_secs(self.obituary as u64)),
            PhaseType::Night => Some(Duration::from_secs(self.night as u64)),
            PhaseType::Testimony => Some(Duration::from_secs(self.testimony as u64)),
            PhaseType::Nomination => Some(Duration::from_secs(self.nomination as u64)),
            PhaseType::Adjournment => Some(Duration::from_secs(self.adjournment as u64)),
            PhaseType::Recess => None,
        }
    }
    pub fn game_ends_instantly(&self)->bool{
        [self.obituary, self.discussion, self.nomination, self.night, self.dusk].iter().all(|t| *t == 0)
    }
}
impl Default for PhaseTimeSettings{
    fn default() -> Self {
        Self{
            briefing:45,
            obituary:20,
            discussion:100,
            nomination:100,
            adjournment:60,
            testimony:30,
            judgement:30,
            final_words:10,
            dusk:30,
            night:60,
        }
    }
}
