//! Canonical names, plus the spellings used by older saves (the first version stored French names).
use serde::{Deserialize, Deserializer};
use std::collections::BTreeMap;

/// Owner of the player's own builds.
pub const ME: &str = "me";

pub fn is_me(owner: &str) -> bool { owner == ME || owner == "moi" }

pub fn rarity(r: &str) -> String {
    match r {
        "Suprême" => "Supreme", "Éternel" => "Eternal", "Divin" => "Divine", "Transcendant" => "Transcendent",
        other => other,
    }.to_string()
}

/// "8", 8 and the older "Monde 8" all mean world 8.
pub fn world<'de, D: Deserializer<'de>>(d: D) -> Result<Option<u8>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Raw { N(u8), S(String) }
    Ok(match Option::<Raw>::deserialize(d)? {
        Some(Raw::N(n)) => Some(n),
        Some(Raw::S(s)) => s.chars().filter(|c| c.is_ascii_digit()).collect::<String>().parse().ok(),
        None => None,
    })
}

pub fn world_or_zero<'de, D: Deserializer<'de>>(d: D) -> Result<u8, D::Error> { Ok(world(d)?.unwrap_or(0)) }

pub fn rarity_map<'de, D: Deserializer<'de>>(d: D) -> Result<BTreeMap<String, Option<f64>>, D::Error> {
    let m = BTreeMap::<String, Option<f64>>::deserialize(d)?;
    Ok(m.into_iter().map(|(k, v)| (rarity(&k), v)).collect())
}

pub fn rarity_opt<'de, D: Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    Ok(Option::<String>::deserialize(d)?.map(|r| rarity(&r)))
}

#[cfg(test)]
mod tests {
    use crate::forge::Observation;
    use crate::stats::Snapshot;
    #[test]
    fn reads_older_saves() {
        let o: Observation = serde_json::from_str(
            r#"{"id":null,"label":"x","luck":1.0,"items":2,"world":"Monde 8","pct":{"Divin":6.9,"Éternel":null}}"#).unwrap();
        assert_eq!(o.world, Some(8));
        assert!(o.pct.contains_key("Divine") && o.pct.contains_key("Eternal"));
        let s: Snapshot = serde_json::from_str(r#"{"name":"AK47","rarity":"Suprême","owner":"moi"}"#).unwrap();
        assert_eq!(s.rarity.as_deref(), Some("Supreme"));
        assert!(super::is_me(&s.owner));
    }
}
