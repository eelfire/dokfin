use rusqlite::{Connection, params};
use serde::Serialize;
use anyhow::Context;
use crate::core::errors::DokfinError;

#[derive(Debug, Serialize)]
pub struct PpfAccount {
    pub id: String,
    pub entity_id: Option<String>,
    pub account_no: String,
    pub bank_post_office: String,
    pub opened_date: String,
    pub maturity_date: String,
    pub extended_count: i64,
    pub extension_type: Option<String>,
    pub current_balance: f64,
    pub annual_contribution: Option<f64>,
}

pub fn create(conn: &Connection, ppf: &PpfAccount) -> anyhow::Result<()> {
    let exists: bool = conn.query_row("SELECT COUNT(*) > 0 FROM ppf_accounts WHERE id = ?1", params![ppf.id], |row| row.get(0)).unwrap_or(false);
    if exists { return Err(DokfinError::AlreadyExists(format!("PPF '{}' already exists", ppf.id)).into()); }
    conn.execute(
        "INSERT INTO ppf_accounts (id, entity_id, account_no, bank_post_office, opened_date, maturity_date, extended_count, extension_type, current_balance, annual_contribution) \
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
        params![ppf.id, ppf.entity_id, ppf.account_no, ppf.bank_post_office, ppf.opened_date, ppf.maturity_date, ppf.extended_count, ppf.extension_type, ppf.current_balance, ppf.annual_contribution],
    ).context("Failed to create PPF")?;
    Ok(())
}

pub fn extend(conn: &Connection, id: &str, ext_type: &str) -> anyhow::Result<()> {
    let updated = conn.execute(
        "UPDATE ppf_accounts SET extended_count = extended_count + 1, extension_type = ?1 WHERE id = ?2",
        params![ext_type, id],
    )?;
    if updated == 0 { return Err(DokfinError::NotFound(format!("PPF '{id}' not found")).into()); }
    Ok(())
}

pub fn contribute(conn: &Connection, id: &str, amount: f64) -> anyhow::Result<()> {
    let updated = conn.execute(
        "UPDATE ppf_accounts SET current_balance = current_balance + ?1, annual_contribution = COALESCE(annual_contribution, 0) + ?1 WHERE id = ?2",
        params![amount, id],
    )?;
    if updated == 0 { return Err(DokfinError::NotFound(format!("PPF '{id}' not found")).into()); }
    Ok(())
}

pub fn list_all(conn: &Connection) -> anyhow::Result<Vec<PpfAccount>> {
    let mut stmt = conn.prepare(
        "SELECT id, entity_id, account_no, bank_post_office, opened_date, maturity_date, \
         extended_count, extension_type, current_balance, annual_contribution \
         FROM ppf_accounts ORDER BY opened_date",
    )?;
    let rows = stmt.query_map([], |row| Ok(PpfAccount {
        id: row.get(0)?, entity_id: row.get(1)?, account_no: row.get(2)?,
        bank_post_office: row.get(3)?, opened_date: row.get(4)?, maturity_date: row.get(5)?,
        extended_count: row.get(6)?, extension_type: row.get(7)?, current_balance: row.get(8)?,
        annual_contribution: row.get(9)?,
    }))?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}
