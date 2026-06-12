use rusqlite::{Connection, params};
use serde::Serialize;
use anyhow::Context;

use crate::core::errors::DokfinError;

#[derive(Debug, Serialize)]
pub struct Document {
    pub id: String,
    pub file_path: String,
    pub original_name: Option<String>,
    pub category: String,
    pub entity_id: Option<String>,
    pub added_date: Option<String>,
    pub encrypted: bool,
    pub tags: Vec<String>,
    pub created_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct DocumentReminder {
    pub id: i64,
    pub document_id: String,
    pub reminder_type: String,
    pub due_date: String,
    pub notified: bool,
}

pub fn create(conn: &Connection, doc: &Document) -> anyhow::Result<()> {
    let exists: bool = conn
        .query_row(
            "SELECT COUNT(*) > 0 FROM documents WHERE id = ?1",
            params![doc.id],
            |row| row.get(0),
        )
        .unwrap_or(false);

    if exists {
        return Err(DokfinError::AlreadyExists(format!(
            "Document '{}' already exists",
            doc.id
        ))
        .into());
    }

    conn.execute(
        "INSERT INTO documents (id, file_path, original_name, category, entity_id, added_date, encrypted) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            doc.id,
            doc.file_path,
            doc.original_name,
            doc.category,
            doc.entity_id,
            doc.added_date,
            doc.encrypted as i32,
        ],
    )
    .context("Failed to create document")?;

    for tag in &doc.tags {
        conn.execute(
            "INSERT INTO document_tags (document_id, tag) VALUES (?1, ?2)",
            params![doc.id, tag],
        )?;
    }

    Ok(())
}

pub fn get(conn: &Connection, id: &str) -> anyhow::Result<Document> {
    let mut doc = conn.query_row(
        "SELECT id, file_path, original_name, category, entity_id, added_date, encrypted, created_at \
         FROM documents WHERE id = ?1",
        params![id],
        |row| {
            Ok(Document {
                id: row.get(0)?,
                file_path: row.get(1)?,
                original_name: row.get(2)?,
                category: row.get(3)?,
                entity_id: row.get(4)?,
                added_date: row.get(5)?,
                encrypted: row.get::<_, i32>(6)? != 0,
                tags: Vec::new(),
                created_at: row.get(7)?,
            })
        },
    )
    .map_err(|_| DokfinError::NotFound(format!("Document '{id}' not found")))?;

    let mut tag_stmt = conn.prepare("SELECT tag FROM document_tags WHERE document_id = ?1")?;
    let tags: Vec<String> = tag_stmt
        .query_map(params![id], |row| row.get(0))?
        .collect::<Result<Vec<_>, _>>()?;
    doc.tags = tags;

    Ok(doc)
}

pub fn list_all(conn: &Connection) -> anyhow::Result<Vec<Document>> {
    let mut stmt = conn.prepare(
        "SELECT id, file_path, original_name, category, entity_id, added_date, encrypted, created_at \
         FROM documents ORDER BY added_date DESC",
    )?;

    let mut docs: Vec<Document> = Vec::new();
    let rows = stmt.query_map([], |row| {
        Ok(Document {
            id: row.get(0)?,
            file_path: row.get(1)?,
            original_name: row.get(2)?,
            category: row.get(3)?,
            entity_id: row.get(4)?,
            added_date: row.get(5)?,
            encrypted: row.get::<_, i32>(6)? != 0,
            tags: Vec::new(),
            created_at: row.get(7)?,
        })
    })?;

    for row in rows {
        docs.push(row?);
    }

    for doc in &mut docs {
        let mut tag_stmt = conn.prepare("SELECT tag FROM document_tags WHERE document_id = ?1")?;
        let tags: Vec<String> = tag_stmt
            .query_map(params![doc.id.as_str()], |row| row.get(0))?
            .collect::<Result<Vec<_>, _>>()?;
        doc.tags = tags;
    }

    Ok(docs)
}

pub fn list_by_category(conn: &Connection, category: &str) -> anyhow::Result<Vec<Document>> {
    let mut stmt = conn.prepare(
        "SELECT id, file_path, original_name, category, entity_id, added_date, encrypted, created_at \
         FROM documents WHERE category = ?1 ORDER BY added_date DESC",
    )?;

    let mut docs: Vec<Document> = Vec::new();
    let rows = stmt.query_map(params![category], |row| {
        Ok(Document {
            id: row.get(0)?,
            file_path: row.get(1)?,
            original_name: row.get(2)?,
            category: row.get(3)?,
            entity_id: row.get(4)?,
            added_date: row.get(5)?,
            encrypted: row.get::<_, i32>(6)? != 0,
            tags: Vec::new(),
            created_at: row.get(7)?,
        })
    })?;

    for row in rows {
        docs.push(row?);
    }

    for doc in &mut docs {
        let mut tag_stmt = conn.prepare("SELECT tag FROM document_tags WHERE document_id = ?1")?;
        let tags: Vec<String> = tag_stmt
            .query_map(params![doc.id.as_str()], |row| row.get(0))?
            .collect::<Result<Vec<_>, _>>()?;
        doc.tags = tags;
    }

    Ok(docs)
}

pub fn list_by_tag(conn: &Connection, tag: &str) -> anyhow::Result<Vec<Document>> {
    let mut stmt = conn.prepare(
        "SELECT d.id, d.file_path, d.original_name, d.category, d.entity_id, d.added_date, d.encrypted, d.created_at \
         FROM documents d JOIN document_tags dt ON d.id = dt.document_id \
         WHERE dt.tag = ?1 ORDER BY d.added_date DESC",
    )?;

    let mut docs: Vec<Document> = Vec::new();
    let rows = stmt.query_map(params![tag], |row| {
        Ok(Document {
            id: row.get(0)?,
            file_path: row.get(1)?,
            original_name: row.get(2)?,
            category: row.get(3)?,
            entity_id: row.get(4)?,
            added_date: row.get(5)?,
            encrypted: row.get::<_, i32>(6)? != 0,
            tags: Vec::new(),
            created_at: row.get(7)?,
        })
    })?;

    for row in rows {
        docs.push(row?);
    }

    for doc in &mut docs {
        let mut tag_stmt = conn.prepare("SELECT tag FROM document_tags WHERE document_id = ?1")?;
        let tags: Vec<String> = tag_stmt
            .query_map(params![doc.id.as_str()], |row| row.get(0))?
            .collect::<Result<Vec<_>, _>>()?;
        doc.tags = tags;
    }

    Ok(docs)
}

pub fn add_reminder(
    conn: &Connection,
    document_id: &str,
    reminder_type: &str,
    due_date: &str,
) -> anyhow::Result<i64> {
    conn.execute(
        "INSERT INTO document_reminders (document_id, reminder_type, due_date) VALUES (?1, ?2, ?3)",
        params![document_id, reminder_type, due_date],
    )
    .context("Failed to add reminder")?;
    Ok(conn.last_insert_rowid())
}

pub fn upcoming_reminders(conn: &Connection, _days: i64) -> anyhow::Result<Vec<DocumentReminder>> {
    let mut stmt = conn.prepare(
        "SELECT id, document_id, reminder_type, due_date, notified \
         FROM document_reminders \
         ORDER BY due_date",
    )?;

    let rows = stmt.query_map([], |row| {
        Ok(DocumentReminder {
            id: row.get(0)?,
            document_id: row.get(1)?,
            reminder_type: row.get(2)?,
            due_date: row.get(3)?,
            notified: row.get::<_, i32>(4)? != 0,
        })
    })?;

    let mut result = Vec::new();
    for row in rows {
        result.push(row?);
    }
    Ok(result)
}
