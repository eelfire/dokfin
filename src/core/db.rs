use anyhow::Context;
use rusqlite::Connection;

pub const SCHEMA: &str = include_str!("../../migrations/001_initial.sql");

const ARCHIVABLE_TABLES: &[&str] =
    &["entities", "family_members", "budgets", "goals", "chit_funds", "holdings", "accounts", "books"];

pub fn initialize(conn: &Connection) -> anyhow::Result<()> {
    conn.execute_batch(SCHEMA).context("Failed to run database migrations")?;

    // ponytail: no migration framework in this project (see CLAUDE.md) — CREATE TABLE IF NOT
    // EXISTS above only helps a brand-new database. A database that already has these tables
    // (the normal case) needs the column added explicitly. SQLite has no ADD COLUMN IF NOT
    // EXISTS, so we just retry and swallow the one expected error instead of tracking a schema
    // version number — add when a second column needs the same treatment.
    for table in ARCHIVABLE_TABLES {
        let sql = format!("ALTER TABLE {table} ADD COLUMN archived_at TEXT");
        if let Err(e) = conn.execute(&sql, []) {
            if !e.to_string().contains("duplicate column name") {
                return Err(e).context(format!("Failed to migrate {table}.archived_at"));
            }
        }
    }

    Ok(())
}
