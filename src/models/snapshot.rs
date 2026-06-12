use rusqlite::{Connection, params};
use serde::Serialize;
use anyhow::Context;
use crate::core::errors::DokfinError;

#[derive(Debug, Serialize)]
pub struct Snapshot {
    pub id: i64,
    pub taken_at: String,
    pub label: Option<String>,
    pub total_assets: f64,
    pub total_liabilities: f64,
    pub net_worth: f64,
    pub breakdown: String,
}

pub fn create(
    conn: &Connection,
    label: Option<&str>,
    total_assets: f64,
    total_liabilities: f64,
    net_worth: f64,
    breakdown: &str,
) -> anyhow::Result<i64> {
    conn.execute(
        "INSERT INTO net_worth_snapshots (label, total_assets, total_liabilities, net_worth, breakdown) \
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![label, total_assets, total_liabilities, net_worth, breakdown],
    ).context("Failed to create snapshot")?;

    Ok(conn.last_insert_rowid())
}

pub fn get(conn: &Connection, id: i64) -> anyhow::Result<Snapshot> {
    conn.query_row(
        "SELECT id, taken_at, label, total_assets, total_liabilities, net_worth, breakdown \
         FROM net_worth_snapshots WHERE id = ?1",
        params![id],
        |row| {
            Ok(Snapshot {
                id: row.get(0)?,
                taken_at: row.get(1)?,
                label: row.get(2)?,
                total_assets: row.get(3)?,
                total_liabilities: row.get(4)?,
                net_worth: row.get(5)?,
                breakdown: row.get(6)?,
            })
        },
    ).map_err(|_| DokfinError::NotFound(format!("Snapshot '{id}' not found")).into())
}

pub fn list_all(conn: &Connection, limit: Option<i64>) -> anyhow::Result<Vec<Snapshot>> {
    let mut stmt = conn.prepare(
        "SELECT id, taken_at, label, total_assets, total_liabilities, net_worth, breakdown \
         FROM net_worth_snapshots ORDER BY taken_at DESC LIMIT ?1"
    )?;

    let rows = stmt.query_map(params![limit.unwrap_or(50)], |row| {
        Ok(Snapshot {
            id: row.get(0)?,
            taken_at: row.get(1)?,
            label: row.get(2)?,
            total_assets: row.get(3)?,
            total_liabilities: row.get(4)?,
            net_worth: row.get(5)?,
            breakdown: row.get(6)?,
        })
    })?;

    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn delete(conn: &Connection, id: i64) -> anyhow::Result<()> {
    let deleted = conn.execute(
        "DELETE FROM net_worth_snapshots WHERE id = ?1",
        params![id],
    ).context("Failed to delete snapshot")?;

    if deleted == 0 {
        return Err(DokfinError::NotFound(format!("Snapshot '{id}' not found")).into());
    }
    Ok(())
}
