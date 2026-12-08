//! Cores: one stat per core, stronger at higher core tiers (1 to 8). Values from the in-game core book.
//!
//! Only some cores change boss DPS. How they combine with each other is not documented, so same-kind bonuses
//! are added together, and damage bonuses of different kinds are added too (one "more damage" multiplier).
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct CoreSlot { pub key: String, pub tier: u8 }

/// What a core does to the DPS model.
#[derive(Clone, Copy, Debug, Serialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Effect {
    /// Each hit sets the target on fire: one tick per second for 3 s, each tick = value% of the hit.
    Burn,
    /// Stacks up to 25 times while you keep hitting. Tick rate unknown: not counted in DPS.
    Poison,
    /// More damage from 50 studs away (bosses included).
    LongRange,
    /// More damage up to 20 studs away (not on flying bosses).
    CloseRange,
    /// More damage after 5 s on the same target; a short break or a new target starts it over.
    Combo,
    /// Share of shots that use no bullet.
    AmmoSaver,
    /// No effect on boss DPS (health, speed, drops, waves...).
    Utility,
}

#[derive(Clone, Debug, Serialize)]
pub struct CoreDef { pub key: &'static str, pub min_tier: u8, pub values: [Option<f64>; 8], pub effect: Effect }

const fn t(v: [f64; 8], from: u8) -> [Option<f64>; 8] {
    let mut out = [None; 8];
    let mut i = (from - 1) as usize;
    while i < 8 { out[i] = Some(v[i]); i += 1; }
    out
}

pub const CORES: &[CoreDef] = &[
    CoreDef { key: "burn", min_tier: 1, values: t([80., 142., 203., 265., 327., 388., 450., 512.], 1), effect: Effect::Burn },
    CoreDef { key: "drop_chance", min_tier: 1, values: t([10., 18., 27., 35., 43., 52., 60., 68.], 1), effect: Effect::Utility },
    CoreDef { key: "vitality", min_tier: 1, values: t([15., 28., 41., 54., 67., 80., 93., 106.], 1), effect: Effect::Utility },
    CoreDef { key: "poison", min_tier: 2, values: t([0., 6., 11., 16., 21., 25., 30., 35.], 2), effect: Effect::Poison },
    CoreDef { key: "speed_on_kill", min_tier: 2, values: t([0., 14., 21., 27., 34., 40., 47., 53.], 2), effect: Effect::Utility },
    CoreDef { key: "long_range", min_tier: 2, values: t([0., 30., 43., 55., 68., 80., 93., 106.], 2), effect: Effect::LongRange },
    CoreDef { key: "luck", min_tier: 2, values: t([0., 5., 10., 15., 21., 26., 31., 36.], 2), effect: Effect::Utility },
    CoreDef { key: "frost", min_tier: 3, values: t([0., 0., 10., 18., 25., 33., 40., 48.], 3), effect: Effect::Utility },
    CoreDef { key: "lifesteal_on_kill", min_tier: 3, values: t([0., 0., 5., 8., 10., 13., 15., 18.], 3), effect: Effect::Utility },
    CoreDef { key: "ammo_saver", min_tier: 3, values: t([0., 0., 21., 27., 34., 40., 47., 53.], 3), effect: Effect::AmmoSaver },
    CoreDef { key: "close_combat", min_tier: 3, values: t([0., 0., 48., 62., 77., 91., 105., 119.], 3), effect: Effect::CloseRange },
    CoreDef { key: "explosion_on_death", min_tier: 4, values: t([0., 0., 0., 8., 14., 19., 25., 31.], 4), effect: Effect::Utility },
    CoreDef { key: "execute", min_tier: 4, values: t([0., 0., 0., 5., 8., 12., 15., 18.], 4), effect: Effect::Utility },
    CoreDef { key: "better_roll", min_tier: 4, values: t([0., 0., 0., -36., -45., -53., -62., -71.], 4), effect: Effect::Utility },
    CoreDef { key: "combo", min_tier: 4, values: t([0., 0., 0., 20., 33., 47., 60., 73.], 4), effect: Effect::Combo },
    CoreDef { key: "dodge", min_tier: 4, values: t([0., 0., 0., 18., 22., 27., 31., 35.], 4), effect: Effect::Utility },
];

pub fn def(key: &str) -> Option<&'static CoreDef> { CORES.iter().find(|c| c.key == key) }

/// Value (%) of a core at a tier, or None when that core doesn't exist at that tier.
pub fn value(slot: &CoreSlot) -> Option<f64> {
    let d = def(&slot.key)?;
    if !(1..=8).contains(&slot.tier) { return None; }
    d.values[(slot.tier - 1) as usize]
}

/// Sum (as a fraction, 1.0 = 100%) of every core of one effect.
pub fn total(slots: &[CoreSlot], effect: Effect) -> f64 {
    slots.iter().filter(|s| def(&s.key).map(|d| d.effect) == Some(effect)).filter_map(value).sum::<f64>() / 100.0
}

/// Boss DPS gain (%) from adding one more core of each kind at `tier`, best first. Cores that don't change
/// boss DPS with the current settings are left out.
#[derive(Clone, Debug, Serialize)]
pub struct CoreGain { pub key: String, pub value: f64, pub gain_pct: f64 }

pub fn best_additions(s: &crate::stats::Snapshot, m: &crate::dps::DpsModel, tier: u8) -> Vec<CoreGain> {
    let base = crate::dps::compute(s, m).boss_dps;
    let mut out: Vec<CoreGain> = CORES.iter().filter(|c| c.effect != Effect::Utility && c.effect != Effect::Poison)
        .filter_map(|c| {
            let slot = CoreSlot { key: c.key.into(), tier };
            let v = value(&slot)?;
            let mut s2 = s.clone();
            s2.cores.push(slot);
            let new = crate::dps::compute(&s2, m).boss_dps;
            let gain = if base > 0.0 { (new / base - 1.0) * 100.0 } else { 0.0 };
            (gain > 1e-9).then(|| CoreGain { key: c.key.into(), value: v, gain_pct: gain })
        }).collect();
    out.sort_by(|a, b| b.gain_pct.partial_cmp(&a.gain_pct).unwrap());
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tiers() {
        assert_eq!(value(&CoreSlot { key: "burn".into(), tier: 8 }), Some(512.0));
        assert_eq!(value(&CoreSlot { key: "combo".into(), tier: 3 }), None); // only from tier 4
        assert_eq!(value(&CoreSlot { key: "combo".into(), tier: 4 }), Some(20.0));
        let s = [CoreSlot { key: "long_range".into(), tier: 2 }, CoreSlot { key: "long_range".into(), tier: 8 }];
        assert!((total(&s, Effect::LongRange) - 1.36).abs() < 1e-9);
        assert_eq!(CORES.len(), 16);
    }
}
