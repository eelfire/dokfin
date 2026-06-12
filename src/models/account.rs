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
        "SELECT id, book_id, name, type, parent_id, meta_json, created_at FROM accounts WHERE id = ?1",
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
         FROM accounts WHERE book_id = ?1 ORDER BY type, name",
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
