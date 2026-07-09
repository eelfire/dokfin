use rusqlite::{Connection, params};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct GoalSummary {
    pub id: String,
    pub name: String,
    pub target_amount: f64,
    pub current_amount: f64,
    pub target_date: String,
    pub progress_percent: f64,
    pub status: String,
}

pub fn list_by_entity(conn: &Connection, entity_id: &str) -> anyhow::Result<Vec<GoalSummary>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, target_amount, current_amount, target_date, status FROM goals \
         WHERE entity_id = ?1 AND archived_at IS NULL ORDER BY target_date",
    )?;

    let rows = stmt.query_map(params![entity_id], |row| {
        let target: f64 = row.get(2)?;
        let current: f64 = row.get(3)?;
        let progress = if target > 0.0 { (current / target) * 100.0 } else { 0.0 };
        Ok(GoalSummary {
            id: row.get(0)?,
            name: row.get(1)?,
            target_amount: target,
            current_amount: current,
            target_date: row.get(4)?,
            progress_percent: progress,
            status: row.get(5)?,
        })
    })?;

    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn list_all(conn: &Connection) -> anyhow::Result<Vec<GoalSummary>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, target_amount, current_amount, target_date, status FROM goals \
         WHERE archived_at IS NULL ORDER BY target_date",
    )?;

    let rows = stmt.query_map([], |row| {
        let target: f64 = row.get(2)?;
        let current: f64 = row.get(3)?;
        let progress = if target > 0.0 { (current / target) * 100.0 } else { 0.0 };
        Ok(GoalSummary {
            id: row.get(0)?,
            name: row.get(1)?,
            target_amount: target,
            current_amount: current,
            target_date: row.get(4)?,
            progress_percent: progress,
            status: row.get(5)?,
        })
    })?;

    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}
