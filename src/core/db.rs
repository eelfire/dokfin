use anyhow::Context;
use rusqlite::Connection;

pub const SCHEMA: &str = include_str!("../../migrations/001_initial.sql");

pub fn initialize(conn: &Connection) -> anyhow::Result<()> {
    conn.execute_batch(SCHEMA).context("Failed to run database migrations")?;
    Ok(())
}
