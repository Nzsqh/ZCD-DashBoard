//! Forge odds from total luck.
//!
//! Total luck is the sum of the luck of every item placed. The rate of each rarity is interpolated between real
//! readings, linear in log(luck) and logit(probability), and kept between the neighbouring readings.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const RARITIES: &[&str] = &["Common", "Uncommon", "Rare", "Epic", "Legendary", "Mythic", "Ancient", "Celestial",
    "Immortal", "Supreme", "Eternal", "Divine", "Cosmic", "Transcendent", "Ethereal", "Primordial", "Sacred"];
const TRACE: f64 = 0.005;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Observation {
    pub id: Option<i64>,
    pub label: String,
    pub luck: f64,
    pub items: Option<i64>,
    #[serde(default, deserialize_with = "crate::names::world")]
    pub world: Option<u8>,
    /// None means the forge showed "<0.01%".
    #[serde(deserialize_with = "crate::names::rarity_map")]
    pub pct: BTreeMap<String, Option<f64>>,
    #[serde(default = "one")]
    pub luck_mult: f64,
    #[serde(default)]
    pub source: String,
}
fn one() -> f64 { 1.0 }

fn idx(r: &str) -> Option<usize> { RARITIES.iter().position(|x| *x == r) }

impl Observation {
    pub fn base_luck_per_item(&self) -> Option<f64> {
        self.items.filter(|n| *n > 0).map(|n| self.luck / n as f64 / self.luck_mult.max(1e-9))
    }
    /// Chance (%) of rarity `r` or better, when the reading covers it.
    pub fn cum(&self, r: &str) -> Option<f64> {
        let i = idx(r)?;
        let shown: Vec<usize> = self.pct.keys().filter_map(|k| idx(k)).collect();
        let (lo, hi) = (*shown.iter().min()?, *shown.iter().max()?);
        if i <= lo { return Some(100.0); }
        if i > hi { return None; }
        let v = |k: &String| self.pct[k].unwrap_or(TRACE);
        let tot: f64 = self.pct.keys().map(v).sum();
        let above: f64 = self.pct.keys().filter(|k| idx(k).map(|j| j >= i).unwrap_or(false)).map(v).sum();
        Some(if tot > 0.0 { (above / tot * 100.0).min(100.0) } else { 0.0 })
    }
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Kind { Observed, Interpolated, Extrapolated, Unknown }

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Est { pub pct: Option<f64>, pub kind: Kind }

fn logit(p: f64) -> f64 { let p = p.clamp(1e-6, 1.0 - 1e-6); (p / (1.0 - p)).ln() }
fn inv_logit(y: f64) -> f64 { 1.0 / (1.0 + (-y).exp()) }

pub struct Model { obs: Vec<Observation> }

impl Model {
    pub fn new(mut obs: Vec<Observation>) -> Self {
        obs.sort_by(|a, b| a.luck.partial_cmp(&b.luck).unwrap());
        Self { obs }
    }
    fn points(&self, r: &str) -> Vec<(f64, f64)> {
        let mut pts: Vec<(f64, f64)> = self.obs.iter().filter_map(|o| {
            let c = o.cum(r)?;
            (o.luck > 0.0 && c > 0.0 && c < 100.0).then(|| (o.luck.log10(), logit(c / 100.0)))
        }).collect();
        pts.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        pts.dedup_by(|a, b| (a.0 - b.0).abs() < 1e-12);
        pts
    }
    fn bounds(&self, r: &str, luck: f64) -> (f64, f64) {
        let (mut lo, mut hi) = (0.0_f64, 100.0_f64);
        for o in &self.obs {
            let Some(c) = o.cum(r) else { continue };
            if o.luck <= luck * 1.005 { lo = lo.max(c); }
            if o.luck >= luck * 0.995 { hi = hi.min(c); }
        }
        (lo, hi.max(lo))
    }
    fn raw(&self, r: &str, luck: f64) -> Est {
        let pts = self.points(r);
        let x = luck.log10();
        if pts.len() < 2 { return Est { pct: None, kind: Kind::Unknown }; }
        for w in pts.windows(2) {
            let ((x0, y0), (x1, y1)) = (w[0], w[1]);
            if x0 <= x && x <= x1 {
                let y = if x1 > x0 { y0 + (y1 - y0) * (x - x0) / (x1 - x0) } else { y0 };
                return Est { pct: Some(inv_logit(y) * 100.0), kind: Kind::Interpolated };
            }
        }
        let ((x0, y0), (x1, y1)) = if x < pts[0].0 { (pts[0], pts[1]) } else { (pts[pts.len() - 2], pts[pts.len() - 1]) };
        let slope = if x1 > x0 { (y1 - y0) / (x1 - x0) } else { 0.0 };
        // Readings of a brand-new rarity all sit at one luck level: no trend to extend downwards.
        if x < pts[0].0 && (y1 - y0).abs() < 0.05 { return Est { pct: None, kind: Kind::Unknown }; }
        Est { pct: Some(inv_logit(y0 + slope * (x - x0)) * 100.0), kind: Kind::Extrapolated }
    }
    pub fn p_at_least(&self, r: &str, luck: f64) -> Est {
        if luck <= 0.0 { return Est { pct: Some(if r == RARITIES[0] { 100.0 } else { 0.0 }), kind: Kind::Observed }; }
        let e = self.raw(r, luck);
        let (lo, hi) = self.bounds(r, luck);
        match e.pct {
            None if lo >= 99.995 => Est { pct: Some(100.0), kind: Kind::Observed },
            None if hi <= 0.005 => Est { pct: Some(0.0), kind: Kind::Observed },
            None => e,
            Some(p) if p >= hi || p <= lo => {
                let v = p.clamp(lo, hi);
                Est { pct: Some(v), kind: if v == 0.0 || v == 100.0 { Kind::Observed } else { e.kind } }
            }
            Some(_) => e,
        }
    }
    /// Chance of each exact rarity, highest first.
    pub fn distribution(&self, luck: f64) -> Vec<(String, Est)> {
        let rank = |k: Kind| match k { Kind::Observed => 0, Kind::Interpolated => 1, Kind::Extrapolated => 2, Kind::Unknown => 3 };
        let mut out = Vec::new();
        let mut prev: Option<Est> = None;
        for r in RARITIES.iter().rev() {
            let e = self.p_at_least(r, luck);
            let Some(p) = e.pct else { continue };
            let exact = (p - prev.and_then(|x| x.pct).unwrap_or(0.0)).max(0.0);
            let kind = if rank(e.kind) >= rank(prev.map(|x| x.kind).unwrap_or(Kind::Observed)) { e.kind }
                       else { prev.unwrap().kind };
            if exact >= 0.005 { out.push((r.to_string(), Est { pct: Some(exact), kind })); }
            prev = Some(e);
        }
        out
    }
    pub fn luck_needed(&self, r: &str, target_pct: f64) -> Est {
        let pts = self.points(r);
        if pts.len() < 2 { return Est { pct: None, kind: Kind::Unknown }; }
        let y = logit(target_pct / 100.0);
        for w in pts.windows(2) {
            let ((x0, y0), (x1, y1)) = (w[0], w[1]);
            if y0.min(y1) <= y && y <= y0.max(y1) && y1 != y0 {
                return Est { pct: Some(10f64.powf(x0 + (y - y0) * (x1 - x0) / (y1 - y0))), kind: Kind::Interpolated };
            }
        }
        let ((x0, y0), (x1, y1)) = if y > pts[pts.len() - 1].1 { (pts[pts.len() - 2], pts[pts.len() - 1]) } else { (pts[0], pts[1]) };
        if y1 == y0 { return Est { pct: None, kind: Kind::Unknown }; }
        Est { pct: Some(10f64.powf(x0 + (y - y0) * (x1 - x0) / (y1 - y0))), kind: Kind::Extrapolated }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Batch { pub items: i64, pub luck: f64, pub pct: f64, pub kind: Kind, pub items_per_success: f64 }

/// Forge size that spends the fewest items per success, assuming placed items are used up.
pub fn best_batch(m: &Model, r: &str, luck_per_item: f64, max_items: i64) -> (Option<Batch>, Vec<Batch>) {
    let min = 5i64;
    if luck_per_item <= 0.0 || max_items < min { return (None, vec![]); }
    let mut ns: Vec<i64> = (0..=200).map(|k| ((min as f64) * ((max_items as f64) / min as f64).powf(k as f64 / 200.0)).round() as i64).collect();
    ns.dedup();
    let curve: Vec<Batch> = ns.into_iter().filter_map(|n| {
        let e = m.p_at_least(r, n as f64 * luck_per_item);
        let p = e.pct.filter(|p| *p > 0.0)?;
        Some(Batch { items: n, luck: n as f64 * luck_per_item, pct: p, kind: e.kind, items_per_success: n as f64 / (p / 100.0) })
    }).collect();
    let best = curve.iter().min_by(|a, b| a.items_per_success.partial_cmp(&b.items_per_success).unwrap()).cloned();
    (best, curve)
}

pub fn forges_for(p: f64, conf: f64) -> Option<i64> { if p <= 0.0 { None } else if p >= 1.0 { Some(1) } else { Some(((1.0 - conf).ln() / (1.0 - p).ln()).ceil() as i64) } }

#[cfg(test)]
pub mod tests {
    use super::*;
    pub fn seed() -> Vec<Observation> {
        let raw: serde_json::Value = serde_json::from_str(include_str!("../../seed/seed.json")).unwrap();
        serde_json::from_value(raw["forge_observations"].clone()).unwrap()
    }
    #[test]
    fn reproduces_readings_and_best_batch() {
        let obs = seed();
        let m = Model::new(obs.clone());
        for o in &obs {
            for r in ["Ethereal", "Transcendent", "Cosmic", "Divine"] {
                if let Some(c) = o.cum(r) {
                    if c > 0.05 && c < 99.95 {
                        let p = m.p_at_least(r, o.luck).pct.unwrap();
                        assert!((p - c).abs() <= c * 0.02 + 0.02, "{} {} {} {}", o.label, r, p, c);
                    }
                }
            }
        }
        let w8 = 8433.3e6 / 786.0;
        let d: BTreeMap<String, f64> = m.distribution(786.0 * w8 * 0.99999).into_iter().map(|(k, e)| (k, e.pct.unwrap())).collect();
        assert!((d["Divine"] - 6.9).abs() < 0.1);
        assert!(!d.contains_key("Eternal"));
        let (best, _) = best_batch(&m, "Ethereal", w8, 786);
        assert_eq!(best.unwrap().items, 786);
        assert_eq!(m.p_at_least("Ethereal", 5e10).kind, Kind::Extrapolated);
        let need = m.luck_needed("Ethereal", 10.0);
        assert!((m.p_at_least("Ethereal", need.pct.unwrap()).pct.unwrap() - 10.0).abs() < 1e-6);
        assert_eq!(forges_for(0.05, 0.95), Some(59));
        // World 9: only Primordial and Sacred show up, and Sacred grows slowly with luck.
        let d9: BTreeMap<String, f64> = m.distribution(5.742664e11).into_iter().map(|(k, e)| (k, e.pct.unwrap())).collect();
        assert!((d9["Sacred"] - 45.0).abs() < 0.5 && (d9["Primordial"] - 55.0).abs() < 0.5 && !d9.contains_key("Ethereal"));
        assert!(m.p_at_least("Sacred", 7.418937e11).pct.unwrap() > 46.5);
        assert!(m.p_at_least("Sacred", 8.4e9).pct.is_none());
    }
}
