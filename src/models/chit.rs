use rusqlite::{Connection, params};
use serde::Serialize;

use crate::core::errors::DokfinError;
#[derive(Debug, Serialize)]
pub struct ChitFund {
    pub id: String, pub entity_id: Option<String>, pub name: String,
    pub monthly_amount: f64, pub total_members: i64, pub total_months: i64,
    pub start_date: String, pub end_date: Option<String>,
}

pub fn create(conn: &Connection, fund: &ChitFund) -> anyhow::Result<()> {
    conn.execute(
        "INSERT INTO chit_funds (id, entity_id, name, monthly_amount, total_members, total_months, start_date, end_date) \
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
        params![fund.id, fund.entity_id, fund.name, fund.monthly_amount, fund.total_members, fund.total_months, fund.start_date, fund.end_date],
    )?;
    Ok(())
}

pub fn add_member(conn: &Connection, chit_id: &str, member_name: &str, monthly_contribution: f64) -> anyhow::Result<()> {
    conn.execute(
        "INSERT INTO chit_members (chit_id, member_name, monthly_contribution) VALUES (?1,?2,?3)",
        params![chit_id, member_name, monthly_contribution],
    )?;
    Ok(())
}

pub fn record_auction(conn: &Connection, chit_id: &str, month: i64, winner_name: &str, bid_amount: f64, dividend_per_member: f64) -> anyhow::Result<()> {
    conn.execute(
        "INSERT INTO chit_auctions (chit_id, month, winner_name, bid_amount, dividend_per_member) VALUES (?1,?2,?3,?4,?5)",
        params![chit_id, month, winner_name, bid_amount, dividend_per_member],
    )?;
    Ok(())
}

pub fn list_all(conn: &Connection) -> anyhow::Result<Vec<ChitFund>> {
    let mut stmt = conn.prepare("SELECT id, entity_id, name, monthly_amount, total_members, total_months, start_date, end_date FROM chit_funds WHERE archived_at IS NULL ORDER BY start_date DESC")?;
    let rows = stmt.query_map([], |row| Ok(ChitFund {
        id: row.get(0)?, entity_id: row.get(1)?, name: row.get(2)?,
        monthly_amount: row.get(3)?, total_members: row.get(4)?,
        total_months: row.get(5)?, start_date: row.get(6)?, end_date: row.get(7)?,
    }))?;
    let mut result = Vec::new();
    for row in rows { result.push(row?); }
    Ok(result)
}

pub fn update(
    conn: &Connection,
    id: &str,
    name: Option<&str>,
    monthly_amount: Option<f64>,
    total_members: Option<i64>,
    total_months: Option<i64>,
    start_date: Option<&str>,
    entity_id: Option<&str>,
) -> anyhow::Result<()> {
    let updated = conn.execute(
        "UPDATE chit_funds SET \
         name = COALESCE(?1, name), \
         monthly_amount = COALESCE(?2, monthly_amount), \
         total_members = COALESCE(?3, total_members), \
         total_months = COALESCE(?4, total_months), \
         start_date = COALESCE(?5, start_date), \
         entity_id = COALESCE(?6, entity_id) \
         WHERE id = ?7 AND archived_at IS NULL",
        params![name, monthly_amount, total_members, total_months, start_date, entity_id, id],
    )?;
    if updated == 0 {
        return Err(DokfinError::NotFound(format!("Chit fund '{id}' not found")).into());
    }
    Ok(())
}

pub fn delete(conn: &Connection, id: &str) -> anyhow::Result<()> {
    let updated = conn.execute(
        "UPDATE chit_funds SET archived_at = datetime('now') WHERE id = ?1 AND archived_at IS NULL",
        params![id],
    )?;
    if updated == 0 {
        return Err(DokfinError::NotFound(format!("Chit fund '{id}' not found")).into());
    }
    Ok(())
}

pub fn get_members(conn: &Connection, chit_id: &str) -> anyhow::Result<Vec<serde_json::Value>> {
    let mut stmt = conn.prepare("SELECT member_name, status, monthly_contribution, won_month FROM chit_members WHERE chit_id = ?1 ORDER BY member_name")?;
    let rows = stmt.query_map(params![chit_id], |row| Ok(serde_json::json!({
        "member_name": row.get::<_, String>(0)?, "status": row.get::<_, String>(1)?,
        "monthly_contribution": row.get::<_, f64>(2)?, "won_month": row.get::<_, Option<i64>>(3)?,
    })))?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn get_auctions(conn: &Connection, chit_id: &str) -> anyhow::Result<Vec<serde_json::Value>> {
    let mut stmt = conn.prepare("SELECT month, winner_name, bid_amount, dividend_per_member FROM chit_auctions WHERE chit_id = ?1 ORDER BY month")?;
    let rows = stmt.query_map(params![chit_id], |row| Ok(serde_json::json!({
        "month": row.get::<_, i64>(0)?, "winner_name": row.get::<_, String>(1)?,
        "bid_amount": row.get::<_, f64>(2)?, "dividend_per_member": row.get::<_, Option<f64>>(3)?,
    })))?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}
