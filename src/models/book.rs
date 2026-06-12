use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use anyhow::Context;

use crate::core::errors::DokfinError;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Book {
    pub id: String,
    pub entity_id: Option<String>,
    pub name: String,
    pub currency: String,
    pub fiscal_year_start: String,
    pub created_at: Option<String>,
}

pub fn create(conn: &Connection, book: &Book) -> anyhow::Result<()> {
    let exists: bool = conn
        .query_row(
            "SELECT COUNT(*) > 0 FROM books WHERE id = ?1",
            params![book.id],
            |row| row.get(0),
        )
        .unwrap_or(false);

    if exists {
        return Err(DokfinError::AlreadyExists(format!(
            "Book '{}' already exists",
            book.name
        ))
        .into());
    }

    conn.execute(
        "INSERT INTO books (id, entity_id, name, currency, fiscal_year_start) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            book.id,
            book.entity_id,
            book.name,
            book.currency,
            book.fiscal_year_start,
        ],
    )
    .context("Failed to create book")?;

    Ok(())
}

pub fn get(conn: &Connection, id: &str) -> anyhow::Result<Book> {
    conn.query_row(
        "SELECT id, entity_id, name, currency, fiscal_year_start, created_at FROM books WHERE id = ?1",
        params![id],
        |row| {
            Ok(Book {
                id: row.get(0)?,
                entity_id: row.get(1)?,
                name: row.get(2)?,
                currency: row.get(3)?,
                fiscal_year_start: row.get(4)?,
                created_at: row.get(5)?,
            })
        },
    )
    .map_err(|_| DokfinError::NotFound(format!("Book '{id}' not found")).into())
}

pub fn list(conn: &Connection) -> anyhow::Result<Vec<Book>> {
    let mut stmt = conn.prepare(
        "SELECT id, entity_id, name, currency, fiscal_year_start, created_at FROM books ORDER BY name",
    )?;

    let rows = stmt.query_map([], |row| {
        Ok(Book {
            id: row.get(0)?,
            entity_id: row.get(1)?,
            name: row.get(2)?,
            currency: row.get(3)?,
            fiscal_year_start: row.get(4)?,
            created_at: row.get(5)?,
        })
    })?;

    let mut result = Vec::new();
    for row in rows {
        result.push(row?);
    }
    Ok(result)
}
