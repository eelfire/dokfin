use rusqlite::{Connection, params};
use serde::Serialize;
use anyhow::Context;
use crate::core::errors::DokfinError;

#[derive(Debug, Serialize)]
pub struct SipConfig {
    pub id: String,
    pub holding_id: String,
    pub amount: f64,
    pub frequency: String,
    pub sip_date: i64,
    pub start_date: String,
    pub end_date: Option<String>,
    pub status: String,
    pub created_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct SipCalendarEntry {
    pub sip_id: String,
    pub holding_id: String,
    pub holding_name: String,
    pub amount: f64,
    pub frequency: String,
    pub next_date: String,
}

pub fn create(conn: &Connection, sip: &SipConfig) -> anyhow::Result<()> {
    let exists: bool = conn
        .query_row("SELECT COUNT(*) > 0 FROM sip_configs WHERE id = ?1", params![sip.id], |row| row.get(0))
        .unwrap_or(false);
    if exists {
        return Err(DokfinError::AlreadyExists(format!("SIP '{}' already exists", sip.id)).into());
    }
    conn.execute(
        "INSERT INTO sip_configs (id, holding_id, amount, frequency, sip_date, start_date, end_date, status) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![sip.id, sip.holding_id, sip.amount, sip.frequency, sip.sip_date, sip.start_date, sip.end_date, sip.status],
    ).context("Failed to create SIP")?;
    Ok(())
}

pub fn get(conn: &Connection, id: &str) -> anyhow::Result<SipConfig> {
    conn.query_row(
        "SELECT id, holding_id, amount, frequency, sip_date, start_date, end_date, status, created_at \
         FROM sip_configs WHERE id = ?1",
        params![id],
        |row| Ok(SipConfig {
            id: row.get(0)?, holding_id: row.get(1)?, amount: row.get(2)?,
            frequency: row.get(3)?, sip_date: row.get(4)?, start_date: row.get(5)?,
            end_date: row.get(6)?, status: row.get(7)?, created_at: row.get(8)?,
        }),
    ).map_err(|_| DokfinError::NotFound(format!("SIP '{id}' not found")).into())
}

pub fn list_all(conn: &Connection) -> anyhow::Result<Vec<SipConfig>> {
    let mut stmt = conn.prepare(
        "SELECT id, holding_id, amount, frequency, sip_date, start_date, end_date, status, created_at \
         FROM sip_configs ORDER BY status, start_date DESC"
    )?;
    let rows = stmt.query_map([], |row| Ok(SipConfig {
        id: row.get(0)?, holding_id: row.get(1)?, amount: row.get(2)?,
        frequency: row.get(3)?, sip_date: row.get(4)?, start_date: row.get(5)?,
        end_date: row.get(6)?, status: row.get(7)?, created_at: row.get(8)?,
    }))?;
    let mut result = Vec::new();
    for row in rows { result.push(row?); }
    Ok(result)
}

pub fn list_by_status(conn: &Connection, status: &str) -> anyhow::Result<Vec<SipConfig>> {
    let mut stmt = conn.prepare(
        "SELECT id, holding_id, amount, frequency, sip_date, start_date, end_date, status, created_at \
         FROM sip_configs WHERE status = ?1 ORDER BY start_date DESC"
    )?;
    let rows = stmt.query_map(params![status], |row| Ok(SipConfig {
        id: row.get(0)?, holding_id: row.get(1)?, amount: row.get(2)?,
        frequency: row.get(3)?, sip_date: row.get(4)?, start_date: row.get(5)?,
        end_date: row.get(6)?, status: row.get(7)?, created_at: row.get(8)?,
    }))?;
    let mut result = Vec::new();
    for row in rows { result.push(row?); }
    Ok(result)
}

pub fn delete(conn: &Connection, id: &str) -> anyhow::Result<()> {
    let deleted = conn.execute("DELETE FROM sip_configs WHERE id = ?1", params![id])
        .context("Failed to delete SIP")?;
    if deleted == 0 {
        return Err(DokfinError::NotFound(format!("SIP '{id}' not found")).into());
    }
    Ok(())
}

pub fn get_calendar(conn: &Connection, year: i32, month: u32) -> anyhow::Result<Vec<SipCalendarEntry>> {
    let start_date = format!("{}-{:02}-01", year, month);
    let next_month = if month == 12 { (year + 1, 1) } else { (year, month + 1) };
    let end_date = format!("{}-{:02}-01", next_month.0, next_month.1);

    let mut stmt = conn.prepare(
        "SELECT sc.id, sc.holding_id, h.name, sc.amount, sc.frequency, sc.sip_date, sc.start_date, sc.end_date
         FROM sip_configs sc
         JOIN holdings h ON h.id = sc.holding_id
         WHERE sc.status = 'active'
         AND sc.start_date < ?2
         AND (sc.end_date IS NULL OR sc.end_date >= ?1)
         ORDER BY sc.sip_date"
    )?;

    let rows = stmt.query_map(params![start_date, end_date], |row| {
        let sip_date: i64 = row.get(5)?;
        let day = sip_date.max(1).min(28);
        let next = format!("{}-{:02}-{:02}", year, month, day);
        Ok(SipCalendarEntry {
            sip_id: row.get(0)?,
            holding_id: row.get(1)?,
            holding_name: row.get(2)?,
            amount: row.get(3)?,
            frequency: row.get(4)?,
            next_date: next,
        })
    })?;

    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn record_sip(conn: &Connection, sip_id: &str, date: &str, nav: Option<f64>) -> anyhow::Result<serde_json::Value> {
    let sip = get(conn, sip_id)?;
    let units = if let Some(n) = nav { sip.amount / n } else { 0.0 };

    if nav.is_some() {
        conn.execute(
            "INSERT OR REPLACE INTO nav_history (holding_id, date, nav) VALUES (?1, ?2, ?3)",
            params![sip.holding_id, date, nav],
        )?;
    }

    conn.execute(
        "UPDATE holdings SET quantity = COALESCE(quantity, 0) + ?1, \
         avg_price = CASE WHEN COALESCE(quantity, 0) = 0 THEN ?2 ELSE \
         ((COALESCE(avg_price, 0) * (COALESCE(quantity, 0) - ?1)) + ?3) / COALESCE(quantity, 0) END \
         WHERE id = ?4",
        params![units, nav.unwrap_or(0.0), sip.amount, sip.holding_id],
    )?;

    Ok(serde_json::json!({
        "sip_id": sip_id,
        "holding_id": sip.holding_id,
        "date": date,
        "nav": nav,
        "amount": sip.amount,
        "units_added": (units * 1000.0).round() / 1000.0,
    }))
}
