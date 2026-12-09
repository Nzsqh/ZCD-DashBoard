//! Where the store keeps its data: a SQLite file in the desktop app, or plain maps in the web version
//! (saved by the page as one JSON document). Every table holds one JSON document per row.
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::collections::BTreeMap;

type R<T> = Result<T, String>;
fn e<E: std::fmt::Display>(x: E) -> String { x.to_string() }

pub const TABLES: [&str; 4] = ["snapshots", "attachments", "runs", "forge_obs"];

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct MemDb {
    pub settings: BTreeMap<String, String>,
    pub tables: BTreeMap<String, BTreeMap<i64, String>>,
    pub next_id: i64,
}

pub enum Db {
    Mem(RefCell<MemDb>),
    #[cfg(feature = "sqlite")]
    Sql(rusqlite::Connection),
}

#[cfg(feature = "sqlite")]
const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS snapshots (id INTEGER PRIMARY KEY, data TEXT NOT NULL, created_at TEXT DEFAULT (datetime('now')));
CREATE TABLE IF NOT EXISTS attachments (id INTEGER PRIMARY KEY, data TEXT NOT NULL, equipped INTEGER DEFAULT 0,
    created_at TEXT DEFAULT (datetime('now')));
CREATE TABLE IF NOT EXISTS runs (id INTEGER PRIMARY KEY, data TEXT NOT NULL, created_at TEXT DEFAULT (datetime('now')));
CREATE TABLE IF NOT EXISTS forge_obs (id INTEGER PRIMARY KEY, data TEXT NOT NULL, created_at TEXT DEFAULT (datetime('now')));
";

fn check(table: &str) -> R<()> {
    if TABLES.contains(&table) { Ok(()) } else { Err(format!("unknown table: {table}")) }
}

impl Db {
    #[cfg(feature = "sqlite")]
    pub fn open(path: &std::path::Path) -> R<Self> {
        let conn = rusqlite::Connection::open(path).map_err(e)?;
        conn.execute_batch(SCHEMA).map_err(e)?;
        Ok(Db::Sql(conn))
    }

    /// Data saved earlier by the web version (an empty string starts fresh).
    pub fn from_json(saved: &str) -> R<Self> {
        if saved.trim().is_empty() { return Ok(Db::Mem(RefCell::new(MemDb::default()))); }
        Ok(Db::Mem(RefCell::new(serde_json::from_str(saved).map_err(e)?)))
    }

    pub fn to_json(&self) -> R<String> {
        match self {
            Db::Mem(m) => serde_json::to_string(&*m.borrow()).map_err(e),
            #[cfg(feature = "sqlite")]
            Db::Sql(_) => Err("only the web version saves as JSON".into()),
        }
    }

    pub fn get(&self, key: &str) -> Option<String> {
        match self {
            Db::Mem(m) => m.borrow().settings.get(key).cloned(),
            #[cfg(feature = "sqlite")]
            Db::Sql(c) => {
                use rusqlite::OptionalExtension;
                c.query_row("SELECT value FROM settings WHERE key=?1", [key], |r| r.get::<_, String>(0)).optional().ok().flatten()
            }
        }
    }

    pub fn set(&self, key: &str, value: &str) -> R<()> {
        match self {
            Db::Mem(m) => { m.borrow_mut().settings.insert(key.into(), value.into()); Ok(()) }
            #[cfg(feature = "sqlite")]
            Db::Sql(c) => c.execute("INSERT INTO settings(key,value) VALUES (?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value",
                                    rusqlite::params![key, value]).map(|_| ()).map_err(e),
        }
    }

    pub fn unset(&self, key: &str) -> R<()> {
        match self {
            Db::Mem(m) => { m.borrow_mut().settings.remove(key); Ok(()) }
            #[cfg(feature = "sqlite")]
            Db::Sql(c) => c.execute("DELETE FROM settings WHERE key=?1", [key]).map(|_| ()).map_err(e),
        }
    }

    pub fn insert(&self, table: &str, data: &str) -> R<i64> {
        check(table)?;
        match self {
            Db::Mem(m) => {
                let m = &mut *m.borrow_mut();
                let t = m.tables.entry(table.into()).or_default();
                // Same rule as SQLite: one more than the largest id in use.
                let id = m.next_id.max(t.keys().next_back().copied().unwrap_or(0)) + 1;
                m.next_id = id;
                t.insert(id, data.into());
                Ok(id)
            }
            #[cfg(feature = "sqlite")]
            Db::Sql(c) => {
                c.execute(&format!("INSERT INTO {table}(data) VALUES (?1)"), [data]).map_err(e)?;
                Ok(c.last_insert_rowid())
            }
        }
    }

    pub fn update(&self, table: &str, id: i64, data: &str) -> R<()> {
        check(table)?;
        match self {
            Db::Mem(m) => {
                if let Some(v) = m.borrow_mut().tables.entry(table.into()).or_default().get_mut(&id) { *v = data.into(); }
                Ok(())
            }
            #[cfg(feature = "sqlite")]
            Db::Sql(c) => c.execute(&format!("UPDATE {table} SET data=?1 WHERE id=?2"), rusqlite::params![data, id]).map(|_| ()).map_err(e),
        }
    }

    pub fn delete(&self, table: &str, id: i64) -> R<()> {
        check(table)?;
        match self {
            Db::Mem(m) => { m.borrow_mut().tables.entry(table.into()).or_default().remove(&id); Ok(()) }
            #[cfg(feature = "sqlite")]
            Db::Sql(c) => c.execute(&format!("DELETE FROM {table} WHERE id=?1"), [id]).map(|_| ()).map_err(e),
        }
    }

    pub fn rows(&self, table: &str) -> R<Vec<(i64, String)>> {
        check(table)?;
        match self {
            Db::Mem(m) => Ok(m.borrow().tables.get(table).map(|t| t.iter().map(|(k, v)| (*k, v.clone())).collect()).unwrap_or_default()),
            #[cfg(feature = "sqlite")]
            Db::Sql(c) => {
                let mut st = c.prepare(&format!("SELECT id, data FROM {table} ORDER BY id")).map_err(e)?;
                let it = st.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))).map_err(e)?;
                it.map(|x| x.map_err(e)).collect()
            }
        }
    }

    pub fn count(&self, table: &str) -> R<i64> { Ok(self.rows(table)?.len() as i64) }
}
