use rusqlite::{Connection, params};
use anyhow::Context;

use crate::core::errors::DokfinError;

#[derive(Debug)]
pub struct JournalEntry {
    pub book_id: String,
    pub date: String,
    pub narration: String,
    pub lines: Vec<JournalLine>,
    pub tags: Vec<String>,
}

#[derive(Debug)]
pub struct JournalLine {
    pub account_id: String,
    pub amount: f64,
    pub side: Side,
    pub tds_section: Option<String>,
    pub linked_transaction_id: Option<String>,
}

#[derive(Debug, PartialEq)]
pub enum Side {
    Debit,
    Credit,
}

#[derive(Debug, serde::Serialize)]
pub struct AccountBalance {
    pub account_id: String,
    pub account_name: String,
    pub account_type: String,
    pub balance: f64,
}

#[derive(Debug, serde::Serialize)]
pub struct TrialBalanceRow {
    pub account_id: String,
    pub account_name: String,
    pub account_type: String,
    pub total_debit: f64,
    pub total_credit: f64,
    pub net_debit: f64,
    pub net_credit: f64,
}

pub fn create_entry(conn: &Connection, entry: &JournalEntry) -> anyhow::Result<i64> {
    validate_entry(entry)?;

    let tx = conn.unchecked_transaction()?;

    let book_exists: bool = tx
        .query_row(
            "SELECT COUNT(*) > 0 FROM books WHERE id = ?1",
            params![entry.book_id],
            |row| row.get(0),
        )
        .context("Failed to check book existence")?;

    if !book_exists {
        return Err(DokfinError::NotFound(format!("Book '{}' not found", entry.book_id)).into());
    }

    for line in &entry.lines {
        let account_exists: bool = tx
            .query_row(
                "SELECT COUNT(*) > 0 FROM accounts WHERE id = ?1",
                params![line.account_id],
                |row| row.get(0),
            )
            .context("Failed to check account existence")?;

        if !account_exists {
            return Err(DokfinError::NotFound(format!(
                "Account '{}' not found",
                line.account_id
            ))
            .into());
        }
    }

    tx.execute(
        "INSERT INTO entries (book_id, date, narration) VALUES (?1, ?2, ?3)",
        params![entry.book_id, entry.date, entry.narration],
    )
    .context("Failed to insert entry")?;

    let entry_id = tx.last_insert_rowid();

    for line in &entry.lines {
        tx.execute(
            "INSERT INTO entry_lines (entry_id, account_id, amount, side, tds_section, linked_transaction_id) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                entry_id,
                line.account_id,
                line.amount,
                match line.side {
                    Side::Debit => "debit",
                    Side::Credit => "credit",
                },
                line.tds_section.as_deref(),
                line.linked_transaction_id.as_deref(),
            ],
        )
        .context("Failed to insert entry line")?;
    }

    tx.commit()?;
    Ok(entry_id)
}

fn validate_entry(entry: &JournalEntry) -> anyhow::Result<()> {
    if entry.lines.is_empty() {
        return Err(DokfinError::InvalidInput("Entry must have at least one line".into()).into());
    }

    let total_debit: f64 = entry
        .lines
        .iter()
        .filter(|l| l.side == Side::Debit)
        .map(|l| l.amount)
        .sum();
    let total_credit: f64 = entry
        .lines
        .iter()
        .filter(|l| l.side == Side::Credit)
        .map(|l| l.amount)
        .sum();

    if (total_debit - total_credit).abs() > 0.001 {
        return Err(DokfinError::JournalError(format!(
            "Unbalanced entry: total debit = {total_debit}, total credit = {total_credit}"
        ))
        .into());
    }

    if entry.date.is_empty() {
        return Err(DokfinError::InvalidInput("Date is required".into()).into());
    }

    Ok(())
}

pub fn get_account_balance(conn: &Connection, account_id: &str, as_of_date: Option<&str>) -> anyhow::Result<f64> {
    let account_type: String = conn
        .query_row(
            "SELECT type FROM accounts WHERE id = ?1",
            params![account_id],
            |row| row.get(0),
        )
        .map_err(|_| DokfinError::NotFound(format!("Account '{account_id}' not found")))?;

    let query = if let Some(date) = as_of_date {
        format!(
            "SELECT COALESCE(SUM(CASE WHEN side = 'debit' THEN amount ELSE -amount END), 0) \
             FROM entry_lines el JOIN entries e ON el.entry_id = e.id \
             WHERE el.account_id = ?1 AND e.date <= '{date}'"
        )
    } else {
        "SELECT COALESCE(SUM(CASE WHEN side = 'debit' THEN amount ELSE -amount END), 0) \
         FROM entry_lines el JOIN entries e ON el.entry_id = e.id \
         WHERE el.account_id = ?1"
        .to_string()
    };

    let balance: f64 = conn
        .query_row(&query, params![account_id], |row| row.get(0))
        .unwrap_or(0.0);

    match account_type.as_str() {
        "asset" | "expense" => Ok(balance),
        "liability" | "income" | "equity" => Ok(-balance),
        _ => Ok(balance),
    }
}

pub fn get_trial_balance(
    conn: &Connection,
    book_id: &str,
) -> anyhow::Result<Vec<TrialBalanceRow>> {
    let mut stmt = conn.prepare(
        "SELECT a.id, a.name, a.type,
                COALESCE(SUM(CASE WHEN el.side = 'debit' THEN el.amount ELSE 0 END), 0) as total_debit,
                COALESCE(SUM(CASE WHEN el.side = 'credit' THEN el.amount ELSE 0 END), 0) as total_credit
         FROM accounts a
         LEFT JOIN entry_lines el ON el.account_id = a.id
         LEFT JOIN entries e ON el.entry_id = e.id
         WHERE a.book_id = ?1
         GROUP BY a.id, a.name, a.type
         ORDER BY a.type, a.name",
    )?;

    let rows = stmt.query_map(params![book_id], |row| {
        let total_debit: f64 = row.get(3)?;
        let total_credit: f64 = row.get(4)?;
        let net_debit = if total_debit > total_credit { total_debit - total_credit } else { 0.0 };
        let net_credit = if total_credit > total_debit { total_credit - total_debit } else { 0.0 };

        Ok(TrialBalanceRow {
            account_id: row.get(0)?,
            account_name: row.get(1)?,
            account_type: row.get(2)?,
            total_debit,
            total_credit,
            net_debit,
            net_credit,
        })
    })?;

    let mut result = Vec::new();
    for row in rows {
        result.push(row?);
    }
    Ok(result)
}

pub fn get_balance_sheet(
    conn: &Connection,
    book_id: &str,
) -> anyhow::Result<Vec<AccountBalance>> {
    let mut stmt = conn.prepare(
        "SELECT a.id, a.name, a.type,
                COALESCE(SUM(CASE WHEN el.side = 'debit' THEN el.amount ELSE -el.amount END), 0) as balance
         FROM accounts a
         LEFT JOIN entry_lines el ON el.account_id = a.id
         LEFT JOIN entries e ON el.entry_id = e.id
         WHERE a.book_id = ?1 AND a.type IN ('asset','liability','equity')
         GROUP BY a.id, a.name, a.type
         ORDER BY a.type, a.name",
    )?;

    let rows = stmt.query_map(params![book_id], |row| {
        let account_type: String = row.get(2)?;
        let raw_balance: f64 = row.get(3)?;
        let balance = match account_type.as_str() {
            "asset" => raw_balance,
            "liability" | "equity" => -raw_balance,
            _ => raw_balance,
        };

        Ok(AccountBalance {
            account_id: row.get(0)?,
            account_name: row.get(1)?,
            account_type,
            balance,
        })
    })?;

    let mut result = Vec::new();
    for row in rows {
        result.push(row?);
    }
    Ok(result)
}
