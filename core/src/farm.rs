//! Farm runs: zones ranked by gold per hour, and a gold tracker for readings taken from the screen.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct Run {
    pub id: Option<i64>,
    #[serde(deserialize_with = "crate::names::world_or_zero")]
    pub world: u8,
    pub difficulty: String,
    pub duration_s: f64,
    pub victory: Option<bool>,
    pub gold: f64,
    pub bosses: i64,
    pub build: String,
    pub source: String,
}

pub fn wilson(k: usize, n: usize) -> Option<(f64, f64, f64)> {
    if n == 0 { return None; }
    let (z, nf) = (1.96, n as f64);
    let p = k as f64 / nf;
    let den = 1.0 + z * z / nf;
    let c = (p + z * z / (2.0 * nf)) / den;
    let h = z * (p * (1.0 - p) / nf + z * z / (4.0 * nf * nf)).sqrt() / den;
    Some((p, (c - h).max(0.0), (c + h).min(1.0)))
}

fn t95(n: usize) -> f64 {
    match n { 0..=2 => 12.71, 3 => 4.30, 4 => 3.18, 5 => 2.78, 6 => 2.57, 7 => 2.45, 8 => 2.36, 9 => 2.31,
              10..=14 => 2.26, 15..=19 => 2.14, 20..=29 => 2.09, 30 => 2.05, _ => 1.96 }
}

#[derive(Clone, Debug, Serialize)]
pub struct Zone {
    pub world: u8, pub difficulty: String, pub runs: usize, pub success: Option<f64>,
    pub gold_per_hour: f64, pub median: f64, pub lower_bound: Option<f64>, pub bosses_per_hour: f64, pub reliable: bool,
}

pub fn rank_zones(runs: &[Run], min_runs: usize) -> Vec<Zone> {
    use std::collections::BTreeMap;
    let mut g: BTreeMap<(u8, String), Vec<&Run>> = BTreeMap::new();
    for r in runs.iter().filter(|r| r.duration_s > 0.0) { g.entry((r.world, r.difficulty.clone())).or_default().push(r); }
    let mut out: Vec<Zone> = g.into_iter().map(|((w, d), rs)| {
        let mut gph: Vec<f64> = rs.iter().map(|r| r.gold / (r.duration_s / 3600.0)).collect();
        gph.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let n = gph.len();
        let mean = gph.iter().sum::<f64>() / n as f64;
        let median = if n % 2 == 1 { gph[n / 2] } else { (gph[n / 2 - 1] + gph[n / 2]) / 2.0 };
        let lcb = (n > 1).then(|| {
            let sd = (gph.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n as f64 - 1.0)).sqrt();
            mean - t95(n) * sd / (n as f64).sqrt()
        });
        let known: Vec<_> = rs.iter().filter_map(|r| r.victory).collect();
        let hours: f64 = rs.iter().map(|r| r.duration_s).sum::<f64>() / 3600.0;
        Zone { world: w, difficulty: d, runs: n, success: wilson(known.iter().filter(|v| **v).count(), known.len()).map(|x| x.0),
               gold_per_hour: mean, median, lower_bound: if n >= min_runs { lcb } else { None },
               bosses_per_hour: rs.iter().map(|r| r.bosses as f64).sum::<f64>() / hours, reliable: n >= min_runs }
    }).collect();
    out.sort_by(|a, b| b.lower_bound.unwrap_or(f64::MIN).partial_cmp(&a.lower_bound.unwrap_or(f64::MIN)).unwrap()
        .then(b.gold_per_hour.partial_cmp(&a.gold_per_hour).unwrap()));
    out
}

/// Follows the gold counter from screen readings. A value counts after two identical readings;
/// a rise is income and a drop is spending, never a farm loss.
#[derive(Clone, Debug, Default, Serialize)]
pub struct GoldTracker {
    pub start: Option<f64>, pub current: Option<f64>, pub gained: f64, pub spent: f64,
    pub elapsed_s: f64, cand: Option<f64>, count: u32, t0: Option<f64>,
}

impl GoldTracker {
    pub fn feed(&mut self, t: f64, gold: Option<f64>, conf: f64) {
        let t0 = *self.t0.get_or_insert(t);
        self.elapsed_s = t - t0;
        let Some(g) = gold.filter(|g| *g >= 0.0 && conf >= 0.5) else { return };
        let same = |a: f64, b: f64| (a - b).abs() <= 0.0005 * a.abs().max(b.abs()).max(1.0);
        if self.current.map(|c| same(c, g)).unwrap_or(false) { self.cand = None; self.count = 0; return; }
        if self.cand.map(|c| same(c, g)).unwrap_or(false) { self.count += 1 } else { self.cand = Some(g); self.count = 1; }
        if self.count >= 2 {
            match self.current {
                None => self.start = Some(g),
                Some(c) if g > c => self.gained += g - c,
                Some(c) => self.spent += c - g,
            }
            self.current = Some(g);
            self.cand = None;
            self.count = 0;
        }
    }
    pub fn gold_per_hour(&self) -> Option<f64> {
        (self.elapsed_s >= 10.0 && self.current.is_some()).then(|| self.gained / (self.elapsed_s / 3600.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tracker_gains_spends_misreads() {
        let mut t = GoldTracker::default();
        let seq = [1e6, 1e6, 1.2e6, 1.2e6, 9.9e9, 1.5e6, 1.5e6, 0.9e6, 0.9e6, 1e6, 1e6];
        for (i, g) in seq.iter().enumerate() { t.feed(i as f64 * 10.0, Some(*g), 0.9); }
        assert_eq!(t.start, Some(1e6));
        assert!((t.gained - 6e5).abs() < 1e-6 && (t.spent - 6e5).abs() < 1e-6);
    }
    #[test]
    fn zones_need_sample() {
        let mk = |w: u8, n: usize, g: f64| (0..n).map(|i| Run { world: w, difficulty: "Hard".into(), duration_s: 600.0,
            victory: Some(true), gold: g * (1.0 + i as f64 * 0.01), bosses: 1, ..Default::default() }).collect::<Vec<_>>();
        let mut runs = mk(3, 6, 1e6);
        runs.extend(mk(4, 1, 1e8));
        let z = rank_zones(&runs, 5);
        assert_eq!(z[0].world, 3);
        assert!(!z[1].reliable && z[1].lower_bound.is_none());
        let (p, lo, hi) = wilson(5, 100).unwrap();
        assert!(lo < p && p < hi);
    }
}
