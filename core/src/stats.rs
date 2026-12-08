//! Weapon stats as shown on the in-game card. A stat can be known, zero, absent from the card, or unknown.
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Snapshot {
    pub id: Option<i64>,
    pub name: String,
    pub label: String,
    #[serde(deserialize_with = "crate::names::rarity_opt")]
    pub rarity: Option<String>,
    pub owner: String,
    pub taken_at: Option<String>,
    pub score: Option<f64>,
    pub values: BTreeMap<String, f64>,
    pub absent: BTreeSet<String>,
    /// Cores fitted on the weapon's attachments.
    pub cores: Vec<crate::cores::CoreSlot>,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Serialize)]
pub enum StatState { Known, Zero, Absent, Unknown }

impl Snapshot {
    pub fn state(&self, key: &str) -> StatState {
        match self.values.get(key) {
            Some(v) if *v == 0.0 => StatState::Zero,
            Some(_) => StatState::Known,
            None if self.absent.contains(key) => StatState::Absent,
            None => StatState::Unknown,
        }
    }
    pub fn get(&self, key: &str) -> Option<f64> { self.values.get(key).copied() }
    pub fn with(&self, key: &str, v: f64) -> Snapshot {
        let mut s = self.clone();
        s.values.insert(key.to_string(), v);
        s
    }
}

pub const WEAPON_STATS: &[&str] = &["damage", "fire_rate", "magazine", "reload", "accuracy", "crit_chance",
    "crit_damage", "double_shot", "giant_slayer", "bounce", "piercing", "drop_chance", "gold_drop", "move_speed"];

pub fn display_name(key: &str) -> &str {
    match key {
        "damage" => "Damage", "fire_rate" => "Fire Rate", "magazine" => "Magazine", "magazine_size" => "Magazine Size",
        "reload" => "Reload", "reload_speed" => "Reload Speed", "accuracy" => "Accuracy", "move_speed" => "Move Speed",
        "crit_chance" => "Crit Chance", "crit_damage" => "Crit Damage", "double_shot" => "Double Shot",
        "bounce" => "Bounce", "piercing" => "Piercing", "giant_slayer" => "Giant Slayer",
        "drop_chance" => "Drop Chance", "gold_drop" => "Gold Drop", other => other,
    }
}
