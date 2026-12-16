use std::time::Duration;

use rand::Rng;
use serde::{Serialize, Deserialize};

use crate::{game::modifiers::{ModifierSettings}, vec_set::VecSet};

use super::{phase::PhaseType, role::Role, role_list::{RoleList, RoleOutline}};

/// The index of a setup in a game mode. Setup 0 is labeled "A", setup 1 is "B", and so on.
pub type SetupIndex = u8;

/// The most setups a game mode can have.
pub const MAX_SETUPS: usize = 64;

/// One of a game mode's setups. When a game starts, one setup is picked at random,
/// with probability proportional to its weight, and the game is played with its settings.
/// Every setup in a game mode has a role list of the same length.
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
impl From<&Settings> for Setup {
    fn from(settings: &Settings) -> Self {
        Self {
            weight: default_weight(),
            role_list: settings.role_list.clone(),
            phase_times: settings.phase_times.clone(),
            enabled_roles: settings.enabled_roles.clone(),
            modifiers: settings.modifiers.clone(),
        }
    }
}

/// The settings a lobby is configured with: room-wide settings, and the game mode's setups.
#[derive(Debug, Clone)]
pub struct LobbySettings {
    pub voice_enabled: bool,
    pub random_seed: Option<u64>,
    /// Never empty.
    pub setups: Vec<Setup>,
}
impl Default for LobbySettings {
    fn default() -> Self {
        Self {
            voice_enabled: true,
            random_seed: None,
            setups: vec![Setup::default()],
        }
    }
}
impl LobbySettings {
    /// Picks a setup at random, each with probability proportional to its weight.
    /// If every weight is zero, every setup is equally likely.
    pub fn choose_setup(&self, rng: &mut impl Rng) -> SetupIndex {
        let total: u64 = self.setups.iter().map(|s| u64::from(s.weight)).sum();
        let index = if total == 0 {
            rng.random_range(0..self.setups.len().max(1))
        } else {
            let mut roll = rng.random_range(0..total);
            self.setups.iter().position(|setup| {
                let weight = u64::from(setup.weight);
                if roll < weight { true } else { roll = roll.saturating_sub(weight); false }
            }).unwrap_or(0)
        };
        SetupIndex::try_from(index).unwrap_or(0)
    }
    /// The settings a game is played with, if it gets the setup at `index`.
    pub fn settings_for_setup(&self, index: SetupIndex) -> Option<Settings> {
        let setup = self.setups.get(index as usize)?;
        Some(Settings {
            voice_enabled: self.voice_enabled,
            random_seed: self.random_seed,
            role_list: setup.role_list.clone(),
            phase_times: setup.phase_times.clone(),
            enabled_roles: setup.enabled_roles.clone(),
            modifiers: setup.modifiers.clone(),
        })
    }
    pub fn setup_mut(&mut self, index: SetupIndex) -> Option<&mut Setup> {
        self.setups.get_mut(index as usize)
    }
    /// Resizes every setup's role list to `length`, so all setups have the same length.
    pub fn set_role_list_length(&mut self, length: usize) {
        for setup in &mut self.setups {
            setup.role_list.0.resize(length, RoleOutline::default());
        }
    }
}

/// The settings a game is played with: the room-wide settings, and the settings of the setup the game got.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings{
    #[serde(default = "default_voice_enabled")]
    pub voice_enabled: bool,
    pub random_seed: Option<u64>,
    pub role_list: RoleList,
    pub phase_times: PhaseTimeSettings,
    pub enabled_roles: VecSet<Role>,
    pub modifiers: ModifierSettings,
}
fn default_voice_enabled() -> bool { true }
impl Default for Settings {
    fn default() -> Self {
        Self {
            voice_enabled: true,
            random_seed: None,
            role_list: RoleList::default(),
            phase_times: PhaseTimeSettings::default(),
            enabled_roles: VecSet::default(),
            modifiers: ModifierSettings::default(),
        }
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
