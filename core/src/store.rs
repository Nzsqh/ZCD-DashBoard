//! Local storage (SQLite) and the single entry point used by the desktop app and the dev server:
//! `Store::call(command, args)` returns JSON.
use crate::dps::{self, DpsModel, Metric};
use crate::farm::{self, GoldTracker, Run};
use crate::forge::{self, Observation};
use crate::names::{self, is_me, ME};
use crate::stacking::Line;
use crate::stats::Snapshot;
use crate::db::Db;
use serde_json::{json, Value};
#[cfg(feature = "sqlite")]
use std::path::Path;

pub const SEED: &str = include_str!("../../seed/seed.json");

pub struct Store { pub db: Db, seed: Value, tracker: GoldTracker }

type R<T> = Result<T, String>;
fn e<E: std::fmt::Display>(x: E) -> String { x.to_string() }


impl Store {
    #[cfg(feature = "sqlite")]
    pub fn open(path: &Path) -> R<Self> { Self::with(Db::open(path)?) }
    /// The web version: data saved by the page as JSON (empty to start fresh).
    pub fn from_json(saved: &str) -> R<Self> { Self::with(Db::from_json(saved)?) }
    pub fn to_json(&self) -> R<String> { self.db.to_json() }
    fn with(db: Db) -> R<Self> {
        let s = Store { db, seed: serde_json::from_str(SEED).map_err(e)?, tracker: GoldTracker::default() };
        if s.count("forge_obs")? == 0 {
            for o in s.seed["forge_observations"].as_array().cloned().unwrap_or_default() {
                s.db.insert("forge_obs", &o.to_string())?;
            }
        }
        s.sync_forge_readings()?;
        s.rename_examples()?;
        s.sync_community()?;
        Ok(s)
    }
    /// Adds the forge readings shipped with the app that an older save does not have yet (matched by label).
    fn sync_forge_readings(&self) -> R<()> {
        let have: Vec<String> = self.observations()?.into_iter().map(|o| o.label).collect();
        for o in self.seed["forge_observations"].as_array().cloned().unwrap_or_default() {
            let label = o["label"].as_str().unwrap_or_default();
            if label.starts_with("World 9") && !have.iter().any(|l| l == label) { self.db.insert("forge_obs", &o.to_string())?; }
        }
        Ok(())
    }
    /// Adds the community builds shipped with the app, once each (matched by label).
    pub fn sync_community(&self) -> R<usize> {
        let have: Vec<String> = self.snapshots()?.into_iter().map(|s| s.label).collect();
        let removed = self.get_setting("community_removed").unwrap_or(json!([]));
        let mut n = 0;
        for v in self.seed["community"].as_array().cloned().unwrap_or_default() {
            let s: Snapshot = serde_json::from_value(v).map_err(e)?;
            let gone = removed.as_array().is_some_and(|r| r.iter().any(|x| x.as_str() == Some(s.label.as_str())));
            if !have.contains(&s.label) && !gone { self.add_snapshot(&s)?; n += 1; }
        }
        Ok(n)
    }

    /// Example builds and labels shipped with the app, with their French label (and the label older versions used).
    fn shipped_labels(&self) -> Vec<(String, String, String)> {
        let mut out = vec![];
        for v in self.seed["examples"]["snapshots"].as_array().into_iter().flatten().chain(self.seed["community"].as_array().into_iter().flatten()) {
            let get = |k: &str| v[k].as_str().unwrap_or_default().to_string();
            out.push((get("label"), get("label_fr"), get("legacy_label")));
        }
        out
    }

    /// Older versions stored the example labels in French only, and shipped examples that were later dropped.
    fn rename_examples(&self) -> R<()> {
        for r in self.seed["retired_examples"].as_array().into_iter().flatten() {
            for s in self.snapshots()? {
                if [&r["label"], &r["legacy_label"]].iter().any(|l| l.as_str() == Some(s.label.as_str())) {
                    self.db.delete("snapshots", s.id.unwrap_or(-1))?;
                }
            }
        }
        for s in self.snapshots()? {
            if let Some((en, _, _)) = self.shipped_labels().into_iter().find(|(_, _, old)| !old.is_empty() && *old == s.label) {
                let mut s2 = s.clone();
                s2.label = en;
                self.db.update("snapshots", s.id.unwrap_or(-1), &serde_json::to_string(&s2).map_err(e)?)?;
            }
        }
        Ok(())
    }
    /// Builds the player entered or imported, not counting the shipped community builds.
    fn own_count(&self) -> R<i64> {
        Ok(self.snapshots()?.iter().filter(|s| s.owner != "Discord").count() as i64)
    }
    pub fn memory() -> R<Self> { Self::from_json("") }

    fn count(&self, table: &str) -> R<i64> {
        self.db.count(table)
    }
    pub fn get_setting(&self, key: &str) -> Option<Value> {
        self.db.get(key).and_then(|s| serde_json::from_str(&s).ok())
    }
    pub fn set_setting(&self, key: &str, v: &Value) -> R<()> {
        self.db.set(key, &v.to_string())
    }
    fn rows<T: serde::de::DeserializeOwned>(&self, table: &str) -> R<Vec<(i64, T)>> {
        Ok(self.db.rows(table)?.into_iter().filter_map(|(id, d)| serde_json::from_str(&d).ok().map(|v| (id, v))).collect())
    }
    pub fn snapshots(&self) -> R<Vec<Snapshot>> {
        Ok(self.rows::<Snapshot>("snapshots")?.into_iter().map(|(id, mut s)| { s.id = Some(id); s }).collect())
    }
    pub fn observations(&self) -> R<Vec<Observation>> {
        Ok(self.rows::<Observation>("forge_obs")?.into_iter().map(|(id, mut o)| { o.id = Some(id); o }).collect())
    }
    pub fn runs(&self) -> R<Vec<Run>> {
        Ok(self.rows::<Run>("runs")?.into_iter().map(|(id, mut r)| { r.id = Some(id); r }).collect())
    }
    fn model(&self) -> DpsModel {
        self.get_setting("dps_model").and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default()
    }
    fn boosts(&self) -> Vec<String> {
        self.get_setting("boosts").and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default()
    }
    fn luck_mult(&self) -> f64 { if self.boosts().iter().any(|b| b == "x2_luck") { 2.0 } else { 1.0 } }

    pub fn reference(&self) -> R<Option<Snapshot>> {
        let snaps = self.snapshots()?;
        let rid = self.get_setting("reference").and_then(|v| v.as_i64());
        Ok(snaps.iter().find(|s| Some(s.id.unwrap_or(-1)) == rid).cloned()
            .or_else(|| snaps.iter().filter(|s| is_me(&s.owner)).max_by(|a, b| a.taken_at.cmp(&b.taken_at)).cloned()))
    }

    pub fn add_snapshot(&self, s: &Snapshot) -> R<i64> {
        let id = self.db.insert("snapshots", &serde_json::to_string(s).map_err(e)?)?;
        if is_me(&s.owner) { self.set_setting("reference", &json!(id))?; }
        Ok(id)
    }

    /// Optional example builds offered on first launch.
    pub fn load_examples(&self) -> R<()> {
        for v in self.seed["examples"]["snapshots"].as_array().cloned().unwrap_or_default() {
            let s: Snapshot = serde_json::from_value(v).map_err(e)?;
            self.add_snapshot(&s)?;
        }
        for a in self.seed["examples"]["attachments"].as_array().cloned().unwrap_or_default() {
            self.db.insert("attachments", &a.to_string())?;
        }
        Ok(())
    }

    /// Imports builds, runs and settings from the first (Python) version when this database is new.
    #[cfg(feature = "sqlite")]
    pub fn import_legacy(&self, legacy: &Path) -> R<usize> {
        if !legacy.exists() || self.own_count()? > 0 { return Ok(0); }
        let old = rusqlite::Connection::open(legacy).map_err(e)?;
        let mut n = 0;
        let mut st = old.prepare("SELECT w.name, w.owner, w.rarity, s.label, s.taken_at, s.score, s.stats_json, s.absent_json \
            FROM weapon_snapshots s JOIN weapons w ON w.id=s.weapon_id WHERE s.is_test_data=0 ORDER BY s.id").map_err(e)?;
        let rows = st.query_map([], |r| Ok(Snapshot {
            id: None, name: r.get(0)?, owner: r.get(1)?, rarity: r.get(2)?, label: r.get::<_, Option<String>>(3)?.unwrap_or_default(),
            taken_at: r.get(4)?, score: r.get(5)?,
            values: serde_json::from_str(&r.get::<_, String>(6)?).unwrap_or_default(),
            absent: serde_json::from_str(&r.get::<_, String>(7)?).unwrap_or_default(),
            cores: vec![],
        })).map_err(e)?;
        for s in rows.flatten() { self.add_snapshot(&s)?; n += 1; }
        if let Ok(mut st) = old.prepare("SELECT world, difficulty, duration_s, victory, gold_gained, bosses_killed, build_label, \
            COALESCE(source,'manual'), COALESCE(outcome_known,1) FROM runs WHERE is_test_data=0") {
            let it = st.query_map([], |r| Ok(Run { id: None,
                world: r.get::<_, String>(0)?.chars().filter(|c| c.is_ascii_digit()).collect::<String>().parse().unwrap_or(0), difficulty: r.get(1)?, duration_s: r.get(2)?,
                victory: if r.get::<_, i64>(8)? == 1 { Some(r.get::<_, i64>(3)? == 1) } else { None },
                gold: r.get::<_, Option<f64>>(4)?.unwrap_or(0.0), bosses: r.get::<_, Option<i64>>(5)?.unwrap_or(0),
                build: r.get::<_, Option<String>>(6)?.unwrap_or_default(), source: r.get(7)? })).map_err(e)?;
            for r in it.flatten() { self.db.insert("runs", &json!(r).to_string())?; n += 1; }
        }
        for key in ["boosts", "language", "notation"] {
            if let Ok(v) = old.query_row("SELECT value_json FROM settings WHERE key=?1", [key], |r| r.get::<_, String>(0)) {
                if let Ok(j) = serde_json::from_str::<Value>(&v) { self.set_setting(key, &j)?; }
            }
        }
        Ok(n)
    }

    pub fn call(&mut self, cmd: &str, a: &Value) -> R<Value> {
        let m = self.model();
        match cmd {
            "state" => {
                let r = self.reference()?;
                let b = r.as_ref().map(|s| dps::compute(s, &m));
                let lv = r.as_ref().map(|s| dps::levers(s, &m, Metric::BossDps)).unwrap_or_default();
                let core_tier = r.as_ref().and_then(|s| s.cores.iter().map(|c| c.tier).max()).unwrap_or(8);
                let core_options = r.as_ref().map(|s| crate::cores::best_additions(s, &m, core_tier)).unwrap_or_default();
                let runs = self.runs()?;
                let hours: f64 = runs.iter().map(|x| x.duration_s).sum::<f64>() / 3600.0;
                Ok(json!({
                    "reference": r, "dps": b, "levers": lv, "core_tier": core_tier, "core_options": core_options,
                    "farm": { "runs": runs.len(), "gold_per_hour": (hours > 0.0).then(|| runs.iter().map(|x| x.gold).sum::<f64>() / hours) },
                    "settings": { "language": self.get_setting("language"), "boosts": self.boosts(),
                                  "notation": self.get_setting("notation").unwrap_or(json!("game")), "model": m,
                                  "community_token": self.get_setting("community_token"), "community_mine": self.get_setting("community_mine").unwrap_or(json!([])),
                                  "community_player": self.get_setting("community_player"),
                                  "community_current": self.get_setting("community_current"),
                                  "admin_key": self.get_setting("admin_key"),
                                  "community_published": self.get_setting("community_published"),
                                  "publish_default": self.get_setting("publish_default") },
                    "first_run": self.get_setting("onboarded").is_none(),
                }))
            }
            "compute" => {
                let s: Snapshot = serde_json::from_value(a["snapshot"].clone()).map_err(e)?;
                let b = dps::compute(&s, &m);
                let lv = dps::levers(&s, &m, Metric::BossDps);
                let tier = a["core_tier"].as_u64().map(|t| t as u8)
                    .unwrap_or_else(|| s.cores.iter().map(|c| c.tier).max().unwrap_or(8)).clamp(1, 8);
                Ok(json!({ "dps": b, "levers": lv, "core_tier": tier, "core_options": crate::cores::best_additions(&s, &m, tier) }))
            }
            "required" => {
                let s: Snapshot = serde_json::from_value(a["snapshot"].clone()).map_err(e)?;
                let key = a["stat"].as_str().unwrap_or("damage");
                let target = a["target"].as_f64().ok_or("target")?;
                Ok(json!(dps::required_stat(&s, key, target, &m, Metric::BossDps)))
            }
            "snapshots" => {
                let labels = self.shipped_labels();
                Ok(json!(self.snapshots()?.into_iter().map(|s| {
                    let fr = labels.iter().find(|(en, _, _)| *en == s.label).map(|(_, fr, _)| fr.clone());
                    json!({"snapshot": s, "dps": dps::compute(&s, &m), "label_fr": fr})
                }).collect::<Vec<_>>()))
            }
            "save_snapshot" => {
                let mut s: Snapshot = serde_json::from_value(a["snapshot"].clone()).map_err(e)?;
                s.id = None;
                if s.owner.is_empty() { s.owner = ME.into(); }
                Ok(json!(self.add_snapshot(&s)?))
            }
            "set_reference" => { self.set_setting("reference", &a["id"])?; Ok(json!(true)) }
            "delete_snapshot" => {
                let id = a["id"].as_i64().unwrap_or(-1);
                // A deleted community build must not come back on the next launch.
                if let Some(s) = self.snapshots()?.into_iter().find(|s| s.id == Some(id) && s.owner == "Discord") {
                    let mut removed = self.get_setting("community_removed").unwrap_or(json!([]));
                    if let Some(r) = removed.as_array_mut() { r.push(json!(s.label)); }
                    self.set_setting("community_removed", &removed)?;
                }
                self.db.delete("snapshots", id)?;
                self.db.unset(&format!("card_{id}"))?;
                if self.get_setting("reference").and_then(|v| v.as_i64()) == Some(id) { self.set_setting("reference", &Value::Null)?; }
                Ok(json!(true))
            }
            "compare" => {
                let snaps = self.snapshots()?;
                let find = |id: &Value| snaps.iter().find(|s| s.id == id.as_i64()).cloned();
                let (Some(x), Some(y)) = (find(&a["a"]), find(&a["b"])) else { return Err("build not found".into()) };
                Ok(json!({ "a": dps::compute(&x, &m), "b": dps::compute(&y, &m), "factors": dps::factors(&x, &y, &m) }))
            }
            "forge" => {
                let obs = self.observations()?;
                let model = forge::Model::new(obs.clone());
                let mult = self.luck_mult();
                let mut per_item = serde_json::Map::new();
                for w in 1..=8u8 {
                    let v: Vec<f64> = obs.iter().filter(|o| o.world == Some(w)).filter_map(|o| o.base_luck_per_item()).collect();
                    if !v.is_empty() { per_item.insert(w.to_string(), json!(v.iter().sum::<f64>() / v.len() as f64 * mult)); }
                }
                let luck = match a["luck"].as_f64() {
                    Some(l) => l,
                    None => a["items"].as_object().map(|o| o.iter().map(|(w, n)| {
                        let w: String = w.chars().filter(|c| c.is_ascii_digit()).collect();
                        n.as_f64().unwrap_or(0.0) * per_item.get(&w).and_then(|x| x.as_f64()).unwrap_or(0.0)
                    }).sum()).unwrap_or(0.0),
                };
                let target = names::rarity(a["target"].as_str().unwrap_or("Ethereal"));
                let target = target.as_str();
                let want = a["want"].as_f64().unwrap_or(50.0);
                let fill = a["fill_world"].as_u64().unwrap_or(8).to_string();
                let owned = a["owned"].as_i64().unwrap_or(0);
                let lpi = per_item.get(&fill).and_then(|x| x.as_f64()).unwrap_or(0.0);
                let (best, curve) = forge::best_batch(&model, target, lpi, owned.max(5));
                let now = model.p_at_least(target, luck);
                Ok(json!({
                    "luck": luck, "per_item": per_item, "luck_mult": mult,
                    "distribution": model.distribution(luck), "target_now": now,
                    "forges_90": now.pct.and_then(|p| forge::forges_for(p / 100.0, 0.9)),
                    "need": model.luck_needed(target, want), "best": best,
                    "curve": curve.iter().map(|c| json!([c.items, c.pct])).collect::<Vec<_>>(),
                    "observations": obs,
                }))
            }
            // Builds from the community database: DPS is always recomputed here from their stats.
            "compute_many" => {
                let list: Vec<Snapshot> = serde_json::from_value(a["snapshots"].clone()).map_err(e)?;
                Ok(json!(list.iter().map(|s| dps::compute(s, &m)).collect::<Vec<_>>()))
            }
            "compare_raw" => {
                let x: Snapshot = serde_json::from_value(a["a"].clone()).map_err(e)?;
                let y: Snapshot = serde_json::from_value(a["b"].clone()).map_err(e)?;
                Ok(json!({ "a": dps::compute(&x, &m), "b": dps::compute(&y, &m), "factors": dps::factors(&x, &y, &m) }))
            }
            "add_observation" => {
                let mut o: Observation = serde_json::from_value(a["observation"].clone()).map_err(e)?;
                o.luck_mult = self.luck_mult();
                o.source = format!("entered by hand; gamepasses: {}", self.boosts().join(", "));
                self.db.insert("forge_obs", &json!(o).to_string())?;
                Ok(json!(true))
            }
            "delete_observation" => { self.db.delete("forge_obs", a["id"].as_i64().unwrap_or(-1))?; Ok(json!(true)) }
            "runs" => Ok(json!({ "runs": self.runs()?, "zones": farm::rank_zones(&self.runs()?, 5) })),
            "add_run" => {
                let r: Run = serde_json::from_value(a["run"].clone()).map_err(e)?;
                if r.duration_s <= 0.0 { return Err("invalid duration".into()); }
                self.db.insert("runs", &json!(r).to_string())?;
                Ok(json!(true))
            }
            "gold_reading" => {
                self.tracker.feed(a["t"].as_f64().unwrap_or(0.0), a["gold"].as_f64(), a["conf"].as_f64().unwrap_or(1.0));
                Ok(json!({ "tracker": self.tracker, "gold_per_hour": self.tracker.gold_per_hour() }))
            }
            "reset_tracker" => { self.tracker = GoldTracker::default(); Ok(json!(true)) }
            "attachments" => Ok(json!(self.rows::<Value>("attachments")?.into_iter().map(|(id, v)| json!({"id": id, "item": v})).collect::<Vec<_>>())),
            "stack" => {
                let base: std::collections::BTreeMap<String, f64> = serde_json::from_value(a["base"].clone()).map_err(e)?;
                let lines: Vec<Line> = serde_json::from_value(a["lines"].clone()).map_err(e)?;
                Ok(json!(crate::stacking::apply(&base, &lines)))
            }
            "knowledge" => {
                // Core values live in the engine; their texts come from the seed.
                let cores: Vec<Value> = crate::cores::CORES.iter().map(|c| {
                    let text = self.seed["cores"].as_array().and_then(|l| l.iter().find(|x| x["key"] == c.key)).cloned().unwrap_or(json!({}));
                    json!({ "key": c.key, "min_tier": c.min_tier, "values": c.values, "effect": c.effect,
                            "name": text["name"], "name_fr": text["name_fr"], "text": text["text"], "text_fr": text["text_fr"],
                            "notes": text["notes"], "notes_fr": text["notes_fr"] })
                }).collect();
                Ok(json!({ "mechanics": self.seed["mechanics"], "weapons": self.seed["weapons"],
                           "attachment_stats": self.seed["attachment_stats"], "boosts": self.seed["boosts"], "cores": cores }))
            }
            "get_setting" => Ok(self.get_setting(a["key"].as_str().ok_or("key")?).unwrap_or(Value::Null)),
            "set_setting" => { self.set_setting(a["key"].as_str().ok_or("key")?, &a["value"])?; Ok(json!(true)) }
            "onboard" => {
                self.set_setting("language", &a["language"])?;
                self.set_setting("boosts", &a["boosts"])?;
                if a["examples"].as_bool().unwrap_or(false) && self.own_count()? == 0 { self.load_examples()?; }
                self.set_setting("onboarded", &json!(true))?;
                Ok(json!(true))
            }
            other => Err(format!("unknown command: {other}")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn renames_old_example_labels() {
        let mut s = Store::memory().unwrap();
        for label in ["AK47 — intermédiaire full DPS", "Ami"] {
            s.add_snapshot(&Snapshot { name: "x".into(), label: label.into(), owner: "moi".into(), ..Default::default() }).unwrap();
        }
        s.rename_examples().unwrap();
        let list = s.call("snapshots", &json!({})).unwrap();
        let list: Vec<&Value> = list.as_array().unwrap().iter().filter(|x| x["snapshot"]["owner"] != "Discord").collect();
        assert_eq!(list.len(), 1); // the retired "Ami" example is gone
        assert_eq!(list[0]["snapshot"]["label"], "AK47, full DPS (intermediate)");
        assert_eq!(list[0]["label_fr"], "AK47, full DPS (intermédiaire)");
    }

    #[test]
    fn web_save_round_trip() {
        let s = Store::memory().unwrap();
        let id = s.add_snapshot(&Snapshot { name: "Deagle".into(), owner: "me".into(), ..Default::default() }).unwrap();
        s.set_setting(&format!("card_{id}"), &json!("data:image/webp;base64,AA")).unwrap();
        let saved = s.to_json().unwrap();
        let back = Store::from_json(&saved).unwrap();
        assert_eq!(back.reference().unwrap().unwrap().id, Some(id));
        assert_eq!(back.get_setting(&format!("card_{id}")), Some(json!("data:image/webp;base64,AA")));
        // A new build after reloading never reuses an id.
        assert!(back.add_snapshot(&Snapshot::default()).unwrap() > id);
    }

    #[test]
    fn sqlite_file_matches_memory() {
        let p = std::env::temp_dir().join(format!("zcd-test-{}.sqlite3", std::process::id()));
        let _ = std::fs::remove_file(&p);
        let mut a = Store::open(&p).unwrap();
        let mut b = Store::memory().unwrap();
        for s in [&mut a, &mut b] {
            s.call("onboard", &json!({"language": "en", "boosts": [], "examples": true})).unwrap();
        }
        let (x, y) = (a.call("state", &json!({})).unwrap(), b.call("state", &json!({})).unwrap());
        assert_eq!(x["dps"], y["dps"]);
        assert_eq!(a.snapshots().unwrap().len(), b.snapshots().unwrap().len());
        drop(a);
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn api_end_to_end() {
        let mut s = Store::memory().unwrap();
        let st = s.call("state", &json!({})).unwrap();
        assert_eq!(st["first_run"], json!(true));
        assert!(st["reference"].is_null()); // shipped community builds are never the player's own
        assert_eq!(s.sync_community().unwrap(), 0); // and they are added only once
        let list = s.call("snapshots", &json!({})).unwrap();
        let barrett = list.as_array().unwrap().iter().find(|x| x["snapshot"]["name"] == "Frostbite Barrett").unwrap();
        s.call("delete_snapshot", &json!({"id": barrett["snapshot"]["id"]})).unwrap();
        assert_eq!(s.sync_community().unwrap(), 0); // a deleted community build stays deleted
        let deagle = s.call("snapshots", &json!({})).unwrap().as_array().unwrap().iter()
            .find(|x| x["snapshot"]["name"] == "Galaxy Deagle").cloned().unwrap();
        assert!((deagle["dps"]["boss_dps"].as_f64().unwrap() / 1.4715e12 - 1.0).abs() < 1e-3);
        let raw = json!({"name": "Deagle", "label": "", "values": {"damage": 6369372.0, "fire_rate": 4427.0, "magazine": 61.0,
            "reload": 0.16, "crit_chance": 100.0, "crit_damage": 23.26, "double_shot": 768.0, "giant_slayer": 1751.0}});
        let many = s.call("compute_many", &json!({"snapshots": [raw.clone()]})).unwrap();
        assert!((many[0]["boss_dps"].as_f64().unwrap() / 1.4715e12 - 1.0).abs() < 1e-3);
        s.call("onboard", &json!({"language": "fr", "boosts": ["x2_luck"], "examples": true})).unwrap();
        let st = s.call("state", &json!({})).unwrap();
        assert_eq!(st["reference"]["name"], json!("Pistol"));
        let boss = st["dps"]["boss_dps"].as_f64().unwrap();
        assert!((boss / 2_243_936_853.0 - 1.0).abs() < 1e-8);
        assert_eq!(st["levers"][0]["key"], json!("damage"));
        let f = s.call("forge", &json!({"items": {"8": 786}, "target": "Ethereal", "owned": 786, "fill_world": 8})).unwrap();
        assert!((f["luck"].as_f64().unwrap() / 8433.3e6 - 1.0).abs() < 1e-3);
        assert!((f["target_now"]["pct"].as_f64().unwrap() - 20.0).abs() < 0.1);
        assert_eq!(f["best"]["items"], json!(786));
        s.call("set_setting", &json!({"key": "boosts", "value": []})).unwrap();
        // Older saves spelled worlds "Monde 8".
        let f2 = s.call("forge", &json!({"items": {"Monde 8": 786}})).unwrap();
        assert!((f2["luck"].as_f64().unwrap() / (8433.3e6 / 2.0) - 1.0).abs() < 1e-3);
        assert!(s.call("add_run", &json!({"run": {"world": 8, "difficulty": "Hard", "duration_s": 600.0, "gold": 5e7,
            "bosses": 1, "victory": null, "build": "", "source": "auto"}})).is_ok());
        assert_eq!(s.call("runs", &json!({})).unwrap()["runs"].as_array().unwrap().len(), 1);
        assert!(s.call("nope", &json!({})).is_err());
    }
}
