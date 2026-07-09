use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use anyhow::Context;

use crate::core::errors::DokfinError;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Account {
    pub id: String,
    pub book_id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub account_type: String,
    pub parent_id: Option<String>,
    pub meta_json: Option<String>,
    pub created_at: Option<String>,
}

pub fn create(conn: &Connection, account: &Account) -> anyhow::Result<()> {
    let exists: bool = conn
        .query_row(
            "SELECT COUNT(*) > 0 FROM accounts WHERE id = ?1",
            params![account.id],
            |row| row.get(0),
        )
        .unwrap_or(false);

    if exists {
        return Err(DokfinError::AlreadyExists(format!(
            "Account '{}' already exists",
            account.name
        ))
        .into());
    }

    let valid_types = ["asset", "liability", "income", "expense", "equity"];
    if !valid_types.contains(&account.account_type.as_str()) {
        return Err(DokfinError::InvalidInput(format!(
            "Invalid account type '{}'. Must be one of: {valid_types:?}",
            account.account_type
        ))
        .into());
    }

    conn.execute(
        "INSERT INTO accounts (id, book_id, name, type, parent_id, meta_json) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            account.id,
            account.book_id,
            account.name,
            account.account_type,
            account.parent_id,
            account.meta_json,
        ],
    )
    .context("Failed to create account")?;

    Ok(())
}

pub fn get(conn: &Connection, id: &str) -> anyhow::Result<Account> {
    conn.query_row(
        "SELECT id, book_id, name, type, parent_id, meta_json, created_at FROM accounts \
         WHERE id = ?1 AND archived_at IS NULL",
        params![id],
        |row| {
            Ok(Account {
                id: row.get(0)?,
                book_id: row.get(1)?,
                name: row.get(2)?,
                account_type: row.get(3)?,
                parent_id: row.get(4)?,
                meta_json: row.get(5)?,
                created_at: row.get(6)?,
            })
        },
    )
    .map_err(|_| DokfinError::NotFound(format!("Account '{id}' not found")).into())
}

pub fn list_by_book(conn: &Connection, book_id: &str) -> anyhow::Result<Vec<Account>> {
    let mut stmt = conn.prepare(
        "SELECT id, book_id, name, type, parent_id, meta_json, created_at \
         FROM accounts WHERE book_id = ?1 AND archived_at IS NULL ORDER BY type, name",
    )?;

    let rows = stmt.query_map(params![book_id], |row| {
        Ok(Account {
            id: row.get(0)?,
            book_id: row.get(1)?,
            name: row.get(2)?,
            account_type: row.get(3)?,
            parent_id: row.get(4)?,
            meta_json: row.get(5)?,
            created_at: row.get(6)?,
        })
    })?;

    let mut result = Vec::new();
    for row in rows {
        result.push(row?);
    }
    Ok(result)
}

pub fn update(
    conn: &Connection,
    id: &str,
    name: Option<&str>,
    account_type: Option<&str>,
    parent_id: Option<&str>,
) -> anyhow::Result<()> {
    if let Some(t) = account_type {
        let valid_types = ["asset", "liability", "income", "expense", "equity"];
        if !valid_types.contains(&t) {
            return Err(DokfinError::InvalidInput(format!(
                "Invalid account type '{t}'. Must be one of: {valid_types:?}"
            ))
            .into());
        }
    }

    let updated = conn.execute(
        "UPDATE accounts SET \
         name = COALESCE(?1, name), \
         type = COALESCE(?2, type), \
         parent_id = COALESCE(?3, parent_id) \
         WHERE id = ?4 AND archived_at IS NULL",
        params![name, account_type, parent_id, id],
    )?;

    if updated == 0 {
        return Err(DokfinError::NotFound(format!("Account '{id}' not found")).into());
    }
    Ok(())
}

pub fn delete(conn: &Connection, id: &str) -> anyhow::Result<()> {
    let updated = conn.execute(
        "UPDATE accounts SET archived_at = datetime('now') WHERE id = ?1 AND archived_at IS NULL",
        params![id],
    )?;

    if updated == 0 {
        return Err(DokfinError::NotFound(format!("Account '{id}' not found")).into());
    }
    Ok(())
}
