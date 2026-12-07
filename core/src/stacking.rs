//! Attachment lines to final weapon stats.
//!
//! Percentage stats add up from 0, Crit Chance starts at 5% and caps at 100%, Crit Damage starts at x1.5,
//! and Reload Speed divides the reload time: reload = base / (1 + bonus).
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Line { pub stat: String, pub value: f64, pub rank: Option<String> }

#[derive(Clone, Copy)]
enum Kind { Add, Mul, Div, Pass }

struct Rule { final_key: &'static str, kind: Kind, scale: f64, base: f64, cap: Option<f64> }

fn rule(line: &str) -> Option<Rule> {
    let r = |f, k, scale, base, cap| Some(Rule { final_key: f, kind: k, scale, base, cap });
    match line {
        "giant_slayer" | "double_shot" | "bounce" | "piercing" | "drop_chance" | "gold_drop" | "move_speed" => {
            let key: &'static str = match line {
                "giant_slayer" => "giant_slayer", "double_shot" => "double_shot", "bounce" => "bounce",
                "piercing" => "piercing", "drop_chance" => "drop_chance", "gold_drop" => "gold_drop", _ => "move_speed" };
            r(key, Kind::Add, 1.0, 0.0, None)
        }
        "crit_chance" => r("crit_chance", Kind::Add, 1.0, 5.0, Some(100.0)),
        "crit_damage" => r("crit_damage", Kind::Add, 0.01, 1.5, None),
        "damage" => r("damage", Kind::Mul, 1.0, 0.0, None),
        "fire_rate" => r("fire_rate", Kind::Mul, 1.0, 0.0, None),
        "magazine_size" => r("magazine", Kind::Mul, 1.0, 0.0, None),
        "reload_speed" => r("reload", Kind::Div, 1.0, 0.0, None),
        "accuracy" => r("accuracy", Kind::Pass, 1.0, 0.0, None),
        _ => None,
    }
}

pub fn sums(lines: &[Line]) -> BTreeMap<String, f64> {
    let mut s = BTreeMap::new();
    for l in lines { *s.entry(l.stat.clone()).or_insert(0.0) += l.value; }
    s
}

#[derive(Debug, Serialize)]
pub struct Stacked { pub final_stats: BTreeMap<String, f64>, pub wasted: BTreeMap<String, f64> }

pub fn apply(base: &BTreeMap<String, f64>, lines: &[Line]) -> Stacked {
    let mut fin = base.clone();
    let mut wasted = BTreeMap::new();
    for (k, total) in sums(lines) {
        let Some(r) = rule(&k) else { continue };
        let b = *fin.get(r.final_key).unwrap_or(&r.base);
        let mut v = match r.kind {
            Kind::Add => b + total * r.scale,
            Kind::Mul => b * (1.0 + total / 100.0),
            Kind::Div => if total > -100.0 { b / (1.0 + total / 100.0) } else { b },
            Kind::Pass => b,
        };
        if let Some(cap) = r.cap { if v > cap { wasted.insert(r.final_key.to_string(), v - cap); v = cap; } }
        fin.insert(r.final_key.to_string(), v);
    }
    Stacked { final_stats: fin, wasted }
}

/// Works back from the final stats to the weapon's stats without attachments.
pub fn infer_base(fin: &BTreeMap<String, f64>, lines: &[Line]) -> BTreeMap<String, f64> {
    let mut base = fin.clone();
    for (k, total) in sums(lines) {
        let Some(r) = rule(&k) else { continue };
        let Some(&f) = fin.get(r.final_key) else { continue };
        let b = match r.kind {
            Kind::Add => {
                if r.cap.map(|c| f >= c && r.base + total * r.scale >= c).unwrap_or(false) { r.base }
                else {
                    let b = f - total * r.scale;
                    let tol = if r.scale != 1.0 { r.scale } else { 1.0 };
                    if (b - r.base).abs() <= tol.max(0.01) { r.base } else { b }
                }
            }
            Kind::Mul => f / (1.0 + total / 100.0),
            Kind::Div => f * (1.0 + total / 100.0),
            Kind::Pass => f,
        };
        base.insert(r.final_key.to_string(), b);
    }
    base
}

#[cfg(test)]
mod tests {
    use super::*;
    fn l(s: &str, v: f64) -> Line { Line { stat: s.into(), value: v, rank: None } }
    #[test]
    fn old_ak_matches_display() {
        let lines = vec![l("reload_speed", 355.2), l("giant_slayer", 303.7), l("crit_chance", 93.2), l("bounce", 185.0),
            l("gold_drop", 243.1), l("double_shot", 118.4), l("bounce", 166.5), l("crit_damage", 251.6), l("accuracy", 444.0),
            l("crit_chance", 96.3), l("piercing", 137.6), l("bounce", 172.0), l("giant_slayer", 229.8), l("drop_chance", 36.9),
            l("accuracy", 378.0), l("double_shot", 113.4), l("drop_chance", 36.9), l("damage", 226.8), l("damage", 236.8),
            l("crit_damage", 283.1), l("bounce", 166.5)];
        let fin: BTreeMap<String, f64> = [("damage", 16659.0), ("fire_rate", 858.0), ("reload", 0.16), ("crit_chance", 100.0),
            ("crit_damage", 6.85), ("double_shot", 232.0), ("bounce", 690.0), ("piercing", 138.0), ("giant_slayer", 534.0),
            ("drop_chance", 74.0), ("gold_drop", 243.0), ("accuracy", 82.0)].iter().map(|(k, v)| (k.to_string(), *v)).collect();
        let base = infer_base(&fin, &lines);
        assert_eq!(base["bounce"], 0.0);
        assert_eq!(base["crit_damage"], 1.5);
        let st = apply(&base, &lines);
        assert!((st.final_stats["damage"] - 16659.0).abs() < 1e-6);
        assert!((st.final_stats["bounce"] - 690.0).abs() < 1e-9);
        assert!((st.wasted["crit_chance"] - 94.5).abs() < 1e-9);
    }
    #[test]
    fn reload_speed_halves() {
        let base: BTreeMap<String, f64> = [("reload".to_string(), 1.0)].into();
        assert!((apply(&base, &[l("reload_speed", 100.0)]).final_stats["reload"] - 0.5).abs() < 1e-12);
    }
}
