pub mod core;
pub mod models;
pub mod cli;
pub mod parsers;
pub mod reports;

use std::path::PathBuf;
use std::sync::Mutex;

use rusqlite::Connection;

static DB_PATH: Mutex<Option<PathBuf>> = Mutex::new(None);

pub fn set_db_path(path: PathBuf) {
    let mut db_path = DB_PATH.lock().unwrap();
    *db_path = Some(path);
}

pub fn get_db_path() -> PathBuf {
    let db_path = DB_PATH.lock().unwrap();
    db_path.clone().unwrap_or_else(|| default_db_path())
}

pub fn default_db_path() -> PathBuf {
    let mut path = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
    path.push(".dokfin");
    path.push("dokfin.db");
    path
}

pub fn default_data_dir() -> PathBuf {
    let mut path = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
    path.push(".dokfin");
    path
}

pub fn get_connection() -> anyhow::Result<Connection> {
    let db_path = get_db_path();
    if let Some(parent) = db_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let conn = Connection::open(&db_path)?;
    conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;")?;
    Ok(conn)
}
