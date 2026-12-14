use std::path::Path;
use std::sync::Mutex;

use anyhow::Result;
use rusqlite::Connection;
use serde::Serialize;

/// Registeret over de fysiske enhetene apparatr eier.
pub struct Register {
    db: Mutex<Connection>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Enhet {
    pub id: i64,
    pub navn: String,
    /// For eksempel `shelly`, `modbus` eller `mill`.
    pub slag: String,
    /// IP-adressen på kontor-wifi-en (10.10.0.0/24).
    pub adresse: String,
    pub mac: Option<String>,
    /// Drengen enheten er knyttet til, om noen.
    pub drengr: Option<String>,
    pub opprettet: String,
}

impl Register {
    pub fn apne(sti: &Path) -> Result<Self> {
        if let Some(mappe) = sti.parent() {
            std::fs::create_dir_all(mappe)?;
        }
        Self::med(Connection::open(sti)?)
    }

    pub fn i_minnet() -> Result<Self> {
        Self::med(Connection::open_in_memory()?)
    }

    fn med(db: Connection) -> Result<Self> {
        db.execute_batch(
            "CREATE TABLE IF NOT EXISTS enheter (
                id        INTEGER PRIMARY KEY,
                navn      TEXT NOT NULL UNIQUE,
                slag      TEXT NOT NULL,
                adresse   TEXT NOT NULL,
                mac       TEXT,
                drengr    TEXT,
                opprettet TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ','now'))
            );",
        )?;
        Ok(Self { db: Mutex::new(db) })
    }

    pub fn enheter(&self) -> Result<Vec<Enhet>> {
        let db = self.db.lock().unwrap();
        let mut sp = db.prepare(
            "SELECT id, navn, slag, adresse, mac, drengr, opprettet FROM enheter ORDER BY navn",
        )?;
        let rader = sp.query_map([], |r| {
            Ok(Enhet {
                id: r.get(0)?,
                navn: r.get(1)?,
                slag: r.get(2)?,
                adresse: r.get(3)?,
                mac: r.get(4)?,
                drengr: r.get(5)?,
                opprettet: r.get(6)?,
            })
        })?;
        Ok(rader.collect::<Result<_, _>>()?)
    }

    #[cfg(test)]
    pub fn legg_til(&self, navn: &str, slag: &str, adresse: &str) -> Result<()> {
        self.db.lock().unwrap().execute(
            "INSERT INTO enheter (navn, slag, adresse) VALUES (?1, ?2, ?3)",
            (navn, slag, adresse),
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tester {
    use super::*;

    #[test]
    fn nytt_register_er_tomt() {
        assert!(Register::i_minnet().unwrap().enheter().unwrap().is_empty());
    }

    #[test]
    fn enheter_listes_etter_navn() {
        let r = Register::i_minnet().unwrap();
        r.legg_til("mill-kontor", "mill", "10.10.0.22").unwrap();
        r.legg_til("defa-1", "modbus", "10.10.0.16").unwrap();
        let navn: Vec<_> = r.enheter().unwrap().into_iter().map(|e| e.navn).collect();
        assert_eq!(navn, ["defa-1", "mill-kontor"]);
    }
}
