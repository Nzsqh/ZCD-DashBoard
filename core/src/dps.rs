//! Theoretical DPS from a weapon card.
//!
//! From the in-game codex: crits multiply by Crit Damage, Double Shot fires 1 + S projectiles without using ammo,
//! Giant Slayer has full effect on bosses and half on tanks. Accuracy is ignored by default (its effect is unknown).
use crate::cores::{self, Effect};
use crate::stats::{Snapshot, StatState};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct DpsModel {
    pub crit_cap: Option<f64>,
    pub crit_overcap_extra: bool,
    pub double_shot: bool,
    pub double_shot_consumes_ammo: bool,
    pub accuracy_linear: bool,
    pub giant_slayer: bool,
    pub giant_slayer_vs_tank: bool,
    pub reload_cycle: bool,
    pub absent_as_zero: bool,
    /// Distance to the boss, for Long Shot (from 50 studs) and Close Combat (up to 20 studs): "near", "mid" or "far".
    pub range: String,
    /// Count Combo on bosses (a boss fight keeps you on one target).
    pub combo: bool,
    /// Count Burn: one tick per second of the hit's damage while the target keeps burning.
    pub burn: bool,
}

impl Default for DpsModel {
    fn default() -> Self {
        Self { crit_cap: Some(1.0), crit_overcap_extra: false, double_shot: true, double_shot_consumes_ammo: false,
               accuracy_linear: false, giant_slayer: true, giant_slayer_vs_tank: false, reload_cycle: true,
               absent_as_zero: true, range: "mid".into(), combo: true, burn: true }
    }
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Breakdown {
    pub valid: bool,
    pub crit_multiplier: f64,
    pub projectiles_per_shot: f64,
    pub hit_rate: f64,
    pub avg_damage_per_projectile: f64,
    pub crit_hit_damage: f64,
    pub shots_per_second: f64,
    pub projectiles_per_second: f64,
    pub firing_time: Option<f64>,
    pub cycle_time: Option<f64>,
    pub reload_time: f64,
    pub reload_loss: f64,
    pub uptime: f64,
    pub burst_dps: f64,
    pub sustained_dps: f64,
    pub boss_multiplier: f64,
    pub boss_burst_dps: f64,
    pub boss_dps: f64,
    /// Damage bonus from cores (Long Shot, Close Combat, Combo), as a multiplier.
    pub core_damage_multiplier: f64,
    /// Share of shots that use no bullet (Ammo Saver).
    pub ammo_saved: f64,
    /// Burn damage per second on the boss.
    pub burn_dps: f64,
    pub warnings: Vec<String>,
    pub notes: Vec<String>,
}

/// Stats every weapon card shows. When one is missing it wasn't read, so it must not count as 0.
const ALWAYS_SHOWN: [&str; 5] = ["magazine", "reload", "crit_damage", "crit_chance", "accuracy"];

fn val(s: &Snapshot, k: &str, m: &DpsModel, notes: &mut Vec<String>) -> Option<f64> {
    match s.state(k) {
        StatState::Known | StatState::Zero => s.get(k).filter(|v| v.is_finite()),
        StatState::Absent if m.absent_as_zero && !ALWAYS_SHOWN.contains(&k) => { notes.push(format!("absent:{k}")); Some(0.0) }
        _ => None,
    }
}

pub fn compute(s: &Snapshot, m: &DpsModel) -> Breakdown {
    let mut notes = Vec::new();
    let mut warn = Vec::new();
    let (d, fr) = match (val(s, "damage", m, &mut notes), val(s, "fire_rate", m, &mut notes)) {
        (Some(d), Some(f)) => (d.max(0.0), f.max(0.0)),
        _ => return Breakdown { warnings: vec!["missing_required".into()], ..Default::default() },
    };
    let c = val(s, "crit_chance", m, &mut notes).unwrap_or(0.0) / 100.0;
    // Unread Crit Damage falls back to the game's base x1.5.
    let k = val(s, "crit_damage", m, &mut notes).unwrap_or_else(|| { warn.push("missing:crit_damage".into()); 1.5 });
    let ds = val(s, "double_shot", m, &mut notes).unwrap_or(0.0) / 100.0;
    let g = val(s, "giant_slayer", m, &mut notes).unwrap_or(0.0) / 100.0;
    let mag = val(s, "magazine", m, &mut notes);
    let rel = val(s, "reload", m, &mut notes);
    let acc = val(s, "accuracy", m, &mut notes);

    let f = fr / 60.0;
    let saved = cores::total(&s.cores, Effect::AmmoSaver).clamp(0.0, 0.9);
    if f <= 0.0 { warn.push("zero_fire_rate".into()); }
    let (mut c_eff, mut extra) = (c, 0.0);
    if let Some(cap) = m.crit_cap {
        if c > cap {
            if m.crit_overcap_extra { extra = c - cap; }
            c_eff = cap;
            notes.push("crit_capped".into());
        }
    }
    let crit_mult = (1.0 + c_eff * (k - 1.0)) * (1.0 + extra);
    let proj = if m.double_shot { 1.0 + ds } else { 1.0 };
    let hit = if m.accuracy_linear { acc.map(|a| (a / 100.0).clamp(0.0, 1.0)).unwrap_or(1.0) } else { 1.0 };
    let burst = d * f * crit_mult * proj * hit;

    let (firing, cycle, uptime, reload_t) = match (m.reload_cycle, mag, rel) {
        (true, Some(mg), Some(r)) if mg > 0.0 && f > 0.0 => {
            let shots = (if m.double_shot_consumes_ammo { mg / proj } else { mg }) / (1.0 - saved);
            let ft = shots / f;
            (Some(ft), Some(ft + r), ft / (ft + r), r)
        }
        (true, Some(mg), Some(r)) if mg <= 0.0 => { warn.push("zero_magazine".into()); (Some(0.0), Some(r), 0.0, r) }
        _ => {
            if m.reload_cycle { warn.push("missing:magazine_or_reload".into()); }
            (None, None, if f > 0.0 { 1.0 } else { 0.0 }, rel.unwrap_or(0.0))
        }
    };
    let sustained = burst * uptime;
    let gs = if m.giant_slayer_vs_tank { 0.5 } else { 1.0 };
    let boss_mult = if m.giant_slayer { 1.0 + g * gs } else { 1.0 };
    let core_mult = 1.0
        + if m.range == "far" { cores::total(&s.cores, Effect::LongRange) } else { 0.0 }
        + if m.range == "near" { cores::total(&s.cores, Effect::CloseRange) } else { 0.0 }
        + if m.combo { cores::total(&s.cores, Effect::Combo) } else { 0.0 };
    // The fire can only be lit again once it is out, so a target hit at least every 3 s burns all the time.
    let burn_dps = if m.burn && f > 0.0 { cores::total(&s.cores, Effect::Burn) * d * crit_mult * boss_mult * core_mult } else { 0.0 };
    if cores::total(&s.cores, Effect::Poison) > 0.0 { notes.push("poison_not_counted".into()); }
    Breakdown {
        valid: true, crit_multiplier: crit_mult, projectiles_per_shot: proj, hit_rate: hit,
        avg_damage_per_projectile: d * crit_mult, crit_hit_damage: d * k, shots_per_second: f,
        projectiles_per_second: f * proj * hit, firing_time: firing, cycle_time: cycle, reload_time: reload_t,
        reload_loss: if f > 0.0 { 1.0 - uptime } else { 0.0 }, uptime, burst_dps: burst, sustained_dps: sustained,
        boss_multiplier: boss_mult, boss_burst_dps: burst * boss_mult * core_mult + burn_dps,
        boss_dps: sustained * boss_mult * core_mult + burn_dps,
        core_damage_multiplier: core_mult, ammo_saved: saved, burn_dps,
        warnings: warn, notes,
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Metric { BossDps, SustainedDps, BurstDps }

pub fn metric(s: &Snapshot, m: &DpsModel, which: Metric) -> f64 {
    let b = compute(s, m);
    if !b.valid { return 0.0; }
    match which { Metric::BossDps => b.boss_dps, Metric::SustainedDps => b.sustained_dps, Metric::BurstDps => b.burst_dps }
}

/// DPS gain (%) from +10% on each stat (reload: 10% faster), best first.
#[derive(Clone, Debug, Serialize)]
pub struct Lever { pub key: String, pub gain_pct: f64 }

pub fn levers(s: &Snapshot, m: &DpsModel, which: Metric) -> Vec<Lever> {
    let base = metric(s, m, which);
    let mut out = Vec::new();
    for key in ["damage", "crit_damage", "giant_slayer", "double_shot", "fire_rate", "magazine", "reload"] {
        let Some(v) = s.get(key) else { continue };
        if key == "giant_slayer" && which != Metric::BossDps && which != Metric::BurstDps { continue; }
        let nv = if key == "reload" { v / 1.10 } else if v == 0.0 { 10.0 } else { v * 1.10 };
        let new = metric(&s.with(key, nv), m, which);
        out.push(Lever { key: key.into(), gain_pct: if base > 0.0 { (new / base - 1.0) * 100.0 } else { 0.0 } });
    }
    out.sort_by(|a, b| b.gain_pct.partial_cmp(&a.gain_pct).unwrap());
    out
}

/// Smallest value of one stat that reaches `target`, by bisection. None when that stat alone can't get there.
pub fn required_stat(s: &Snapshot, key: &str, target: f64, m: &DpsModel, which: Metric) -> Option<f64> {
    let cur = s.get(key)?;
    let f = |x: f64| metric(&s.with(key, x), m, which);
    if f(cur) >= target { return Some(cur); }
    if key == "reload" {
        if f(0.0) < target { return None; }
        let (mut lo, mut hi) = (0.0, cur);
        for _ in 0..100 { let mid = (lo + hi) / 2.0; if f(mid) >= target { lo = mid } else { hi = mid } }
        return Some(lo);
    }
    let (mut lo, mut hi) = (cur, cur.max(1.0));
    while f(hi) < target { hi *= 2.0; if hi > cur.abs().max(1.0) * 1e9 { return None; } }
    for _ in 0..100 { let mid = (lo + hi) / 2.0; if f(mid) >= target { hi = mid } else { lo = mid } }
    Some(hi)
}

/// Splits the boss DPS ratio b/a into its multiplicative factors (their product is the ratio).
#[derive(Clone, Debug, Serialize)]
pub struct Factor { pub key: String, pub a: f64, pub b: f64, pub ratio: f64, pub share_pct: f64 }

pub fn factors(a: &Snapshot, b: &Snapshot, m: &DpsModel) -> Vec<Factor> {
    let (ba, bb) = (compute(a, m), compute(b, m));
    if !(ba.valid && bb.valid) || ba.boss_dps <= 0.0 || bb.boss_dps <= 0.0 { return vec![]; }
    let total = (bb.boss_dps / ba.boss_dps).ln();
    let pairs = [
        ("damage", a.get("damage").unwrap_or(0.0), b.get("damage").unwrap_or(0.0)),
        ("fire_rate", ba.shots_per_second, bb.shots_per_second),
        ("crit", ba.crit_multiplier, bb.crit_multiplier),
        ("double_shot", ba.projectiles_per_shot, bb.projectiles_per_shot),
        ("uptime", ba.uptime, bb.uptime),
        ("giant_slayer", ba.boss_multiplier, bb.boss_multiplier),
        // Everything the cores add on top (damage bonus and burn).
        ("cores", ba.boss_dps / (ba.sustained_dps * ba.boss_multiplier), bb.boss_dps / (bb.sustained_dps * bb.boss_multiplier)),
    ];
    let mut out: Vec<Factor> = pairs.iter().filter(|(_, x, y)| *x > 0.0 && *y > 0.0).map(|(k, x, y)| {
        let r = y / x;
        Factor { key: k.to_string(), a: *x, b: *y, ratio: r, share_pct: if total != 0.0 { r.ln() / total * 100.0 } else { 0.0 } }
    }).collect();
    out.sort_by(|p, q| q.ratio.ln().abs().partial_cmp(&p.ratio.ln().abs()).unwrap());
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    fn snap(v: &[(&str, f64)], absent: &[&str]) -> Snapshot {
        Snapshot { values: v.iter().map(|(k, x)| (k.to_string(), *x)).collect::<BTreeMap<_, _>>(),
                   absent: absent.iter().map(|s| s.to_string()).collect(), ..Default::default() }
    }
    pub fn pistol() -> Snapshot {
        snap(&[("damage", 225589.0), ("fire_rate", 4338.0), ("magazine", 103.0), ("reload", 0.61), ("accuracy", 87.0),
               ("crit_chance", 100.0), ("crit_damage", 10.78), ("double_shot", 256.0), ("bounce", 198.0),
               ("giant_slayer", 412.0), ("drop_chance", 90.0)], &["piercing", "gold_drop", "move_speed"])
    }
    fn close(a: f64, b: f64, rel: f64) -> bool { ((a - b) / b).abs() <= rel }

    #[test]
    fn reference_values() {
        let m = DpsModel::default();
        let b = compute(&pistol(), &m);
        assert!(close(b.sustained_dps, 438_268_917.0, 1e-8));
        assert!(close(b.boss_dps, 2_243_936_853.0, 1e-8));
        assert!(close(b.crit_hit_damage, 2_431_849.0, 1e-6));
        assert!((b.uptime - 0.7002).abs() < 1e-4);
        let ak = snap(&[("damage", 47245.0), ("fire_rate", 3398.0), ("magazine", 252.0), ("reload", 0.16),
                        ("crit_chance", 100.0), ("crit_damage", 9.77), ("double_shot", 365.0), ("giant_slayer", 534.0)], &[]);
        let b = compute(&ak, &m);
        assert!(close(b.sustained_dps, 117.34e6, 1e-3) && close(b.boss_dps, 743.91e6, 1e-3));
        let old = snap(&[("damage", 16659.0), ("fire_rate", 858.0), ("magazine", 30.0), ("reload", 0.16),
                         ("crit_chance", 100.0), ("crit_damage", 6.85), ("double_shot", 232.0), ("giant_slayer", 534.0)], &[]);
        assert!(close(compute(&old, &m).boss_dps, 31.91e6, 1e-3));
    }

    #[test]
    fn options_and_edges() {
        let p = pistol();
        let tank = compute(&p, &DpsModel { giant_slayer_vs_tank: true, ..Default::default() });
        assert!((tank.boss_multiplier - 3.06).abs() < 1e-9);
        // Cores: Burn adds value% of the hit per second, Long Shot only counts from far away, Ammo Saver
        // stretches the magazine.
        let m = DpsModel::default();
        let p = pistol();
        let base = compute(&p, &m).boss_dps;
        let mut burnt = p.clone();
        burnt.cores.push(crate::cores::CoreSlot { key: "burn".into(), tier: 1 });
        let b1 = compute(&burnt, &m);
        assert!((b1.burn_dps - 0.8 * b1.avg_damage_per_projectile * b1.boss_multiplier).abs() < 1e-6 * b1.burn_dps);
        let mut far = p.clone();
        far.cores.push(crate::cores::CoreSlot { key: "long_range".into(), tier: 8 });
        assert!((compute(&far, &m).boss_dps - base).abs() < 1e-6 * base); // "mid" by default: no bonus
        let far_m = DpsModel { range: "far".into(), ..m.clone() };
        assert!((compute(&far, &far_m).boss_dps / base - 2.06).abs() < 1e-9);
        let mut saver = p.clone();
        saver.cores.push(crate::cores::CoreSlot { key: "ammo_saver".into(), tier: 8 });
        assert!(compute(&saver, &m).uptime > compute(&p, &m).uptime);
        let best = crate::cores::best_additions(&p, &m, 8);
        // Burn ticks once per second whatever the fire rate: tiny on a fast pistol (about 260 hits/s), so Combo wins.
        assert_eq!(best[0].key, "combo");
        assert!(best.iter().find(|g| g.key == "burn").unwrap().gain_pct < 3.0);
        // A card read without Magazine or Crit Damage must still give a DPS (not 0).
        let partial = snap(&[("damage", 1286407.0), ("fire_rate", 1333.0), ("reload", 0.62), ("crit_chance", 100.0)],
                           &["magazine", "crit_damage"]);
        let bp = compute(&partial, &DpsModel::default());
        assert!(bp.boss_dps > 0.0 && bp.warnings.iter().any(|w| w.starts_with("missing:")));
        let z = snap(&[("damage", 1.0), ("fire_rate", 0.0), ("magazine", 10.0), ("reload", 1.0)], &[]);
        assert_eq!(compute(&z, &DpsModel::default()).sustained_dps, 0.0);
        assert!(!compute(&snap(&[("damage", 1.0)], &[]), &DpsModel::default()).valid);
        let huge = snap(&[("damage", 1e15), ("fire_rate", 1e6), ("crit_chance", 100.0), ("crit_damage", 1e3)], &[]);
        assert!(compute(&huge, &DpsModel::default()).boss_dps.is_finite());
    }

    #[test]
    fn levers_dynamic() {
        let m = DpsModel::default();
        let l = levers(&pistol(), &m, Metric::BossDps);
        assert_eq!(l[0].key, "damage");
        let mag = l.iter().find(|x| x.key == "magazine").unwrap();
        assert!((mag.gain_pct - 2.80).abs() < 0.01);
        let slow = pistol().with("reload", 30.0);
        let l2 = levers(&slow, &m, Metric::BossDps);
        let pos = |v: &Vec<Lever>, k: &str| v.iter().position(|x| x.key == k).unwrap();
        assert!(pos(&l2, "magazine") < pos(&l, "magazine"));
    }

    #[test]
    fn required_and_factors() {
        let m = DpsModel::default();
        let need = required_stat(&pistol(), "damage", 1e10, &m, Metric::BossDps).unwrap();
        assert!(close(need, 225589.0 * 1e10 / 2_243_936_853.0, 1e-6));
        assert!(required_stat(&pistol(), "crit_chance", 1e10, &m, Metric::BossDps).is_none());
        let other = pistol().with("damage", 451178.0);
        let f = factors(&pistol(), &other, &m);
        assert_eq!(f[0].key, "damage");
        assert!((f.iter().map(|x| x.ratio).product::<f64>() - 2.0).abs() < 1e-9);
    }
}
