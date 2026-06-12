use rusqlite::Connection;
use serde::Serialize;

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

pub fn list_all(conn: &Connection) -> anyhow::Result<Vec<PpfAccount>> {
    let mut stmt = conn.prepare(
        "SELECT id, entity_id, account_no, bank_post_office, opened_date, maturity_date, \
         extended_count, extension_type, current_balance, annual_contribution \
         FROM ppf_accounts ORDER BY opened_date",
    )?;

    let rows = stmt.query_map([], |row| {
        Ok(PpfAccount {
            id: row.get(0)?,
            entity_id: row.get(1)?,
            account_no: row.get(2)?,
            bank_post_office: row.get(3)?,
            opened_date: row.get(4)?,
            maturity_date: row.get(5)?,
            extended_count: row.get(6)?,
            extension_type: row.get(7)?,
            current_balance: row.get(8)?,
            annual_contribution: row.get(9)?,
        })
    })?;

    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}
