use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use anyhow::Context;

use crate::core::errors::DokfinError;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Entity {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub entity_type: String,
    pub pan: Option<String>,
    pub aadhaar: Option<String>,
    pub dob: Option<String>,
    pub status: String,
    pub dod: Option<String>,
    pub parent_entity_id: Option<String>,
    pub created_at: Option<String>,
}

pub fn create(conn: &Connection, entity: &Entity) -> anyhow::Result<()> {
    let exists: bool = conn
        .query_row(
            "SELECT COUNT(*) > 0 FROM entities WHERE id = ?1",
            params![entity.id],
            |row| row.get(0),
        )
        .unwrap_or(false);

    if exists {
        return Err(DokfinError::AlreadyExists(format!(
            "Entity '{}' already exists",
            entity.name
        ))
        .into());
    }

    conn.execute(
        "INSERT INTO entities (id, name, type, pan, aadhaar, dob, status, dod, parent_entity_id) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            entity.id,
            entity.name,
            entity.entity_type,
            entity.pan,
            entity.aadhaar,
            entity.dob,
            entity.status,
            entity.dod,
            entity.parent_entity_id,
        ],
    )
    .context("Failed to create entity")?;

    Ok(())
}

pub fn get(conn: &Connection, id: &str) -> anyhow::Result<Entity> {
    conn.query_row(
        "SELECT id, name, type, pan, aadhaar, dob, status, dod, parent_entity_id, created_at \
         FROM entities WHERE id = ?1 AND archived_at IS NULL",
        params![id],
        |row| {
            Ok(Entity {
                id: row.get(0)?,
                name: row.get(1)?,
                entity_type: row.get(2)?,
                pan: row.get(3)?,
                aadhaar: row.get(4)?,
                dob: row.get(5)?,
                status: row.get(6)?,
                dod: row.get(7)?,
                parent_entity_id: row.get(8)?,
                created_at: row.get(9)?,
            })
        },
    )
    .map_err(|_| DokfinError::NotFound(format!("Entity '{id}' not found")).into())
}

pub fn list(conn: &Connection) -> anyhow::Result<Vec<Entity>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, type, pan, aadhaar, dob, status, dod, parent_entity_id, created_at \
         FROM entities WHERE archived_at IS NULL ORDER BY type, name",
    )?;

    let rows = stmt.query_map([], |row| {
        Ok(Entity {
            id: row.get(0)?,
            name: row.get(1)?,
            entity_type: row.get(2)?,
            pan: row.get(3)?,
            aadhaar: row.get(4)?,
            dob: row.get(5)?,
            status: row.get(6)?,
            dod: row.get(7)?,
            parent_entity_id: row.get(8)?,
            created_at: row.get(9)?,
        })
    })?;

    let mut result = Vec::new();
    for row in rows {
        result.push(row?);
    }
    Ok(result)
}

pub fn list_by_type(conn: &Connection, entity_type: &str) -> anyhow::Result<Vec<Entity>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, type, pan, aadhaar, dob, status, dod, parent_entity_id, created_at \
         FROM entities WHERE type = ?1 AND archived_at IS NULL ORDER BY name",
    )?;

    let rows = stmt.query_map(params![entity_type], |row| {
        Ok(Entity {
            id: row.get(0)?,
            name: row.get(1)?,
            entity_type: row.get(2)?,
            pan: row.get(3)?,
            aadhaar: row.get(4)?,
            dob: row.get(5)?,
            status: row.get(6)?,
            dod: row.get(7)?,
            parent_entity_id: row.get(8)?,
            created_at: row.get(9)?,
        })
    })?;

    let mut result = Vec::new();
    for row in rows {
        result.push(row?);
    }
    Ok(result)
}

pub fn update_status(conn: &Connection, id: &str, status: &str, dod: Option<&str>) -> anyhow::Result<()> {
    let updated = conn.execute(
        "UPDATE entities SET status = ?1, dod = ?2 WHERE id = ?3",
        params![status, dod, id],
    )?;

    if updated == 0 {
        return Err(DokfinError::NotFound(format!("Entity '{id}' not found")).into());
    }
    Ok(())
}

pub fn update(
    conn: &Connection,
    id: &str,
    name: Option<&str>,
    entity_type: Option<&str>,
    pan: Option<&str>,
    aadhaar: Option<&str>,
    dob: Option<&str>,
    parent_entity_id: Option<&str>,
) -> anyhow::Result<()> {
    let updated = conn.execute(
        "UPDATE entities SET \
         name = COALESCE(?1, name), \
         type = COALESCE(?2, type), \
         pan = COALESCE(?3, pan), \
         aadhaar = COALESCE(?4, aadhaar), \
         dob = COALESCE(?5, dob), \
         parent_entity_id = COALESCE(?6, parent_entity_id) \
         WHERE id = ?7 AND archived_at IS NULL",
        params![name, entity_type, pan, aadhaar, dob, parent_entity_id, id],
    )?;

    if updated == 0 {
        return Err(DokfinError::NotFound(format!("Entity '{id}' not found")).into());
    }
    Ok(())
}

pub fn delete(conn: &Connection, id: &str) -> anyhow::Result<()> {
    let updated = conn.execute(
        "UPDATE entities SET archived_at = datetime('now') WHERE id = ?1 AND archived_at IS NULL",
        params![id],
    )?;

    if updated == 0 {
        return Err(DokfinError::NotFound(format!("Entity '{id}' not found")).into());
    }
    Ok(())
}

pub fn add_member(
    conn: &Connection,
    entity_id: &str,
    member_entity_id: &str,
    role: &str,
) -> anyhow::Result<()> {
    conn.execute(
        "INSERT INTO entity_members (entity_id, member_entity_id, role) VALUES (?1, ?2, ?3)",
        params![entity_id, member_entity_id, role],
    )
    .context("Failed to add entity member")?;
    Ok(())
}

pub fn list_members(conn: &Connection, entity_id: &str) -> anyhow::Result<Vec<serde_json::Value>> {
    let mut stmt = conn.prepare(
        "SELECT em.id, em.member_entity_id, e.name, em.role, em.created_at \
         FROM entity_members em JOIN entities e ON em.member_entity_id = e.id \
         WHERE em.entity_id = ?1",
    )?;

    let rows = stmt.query_map(params![entity_id], |row| {
        Ok(serde_json::json!({
            "id": row.get::<_, i64>(0)?,
            "member_entity_id": row.get::<_, String>(1)?,
            "member_name": row.get::<_, String>(2)?,
            "role": row.get::<_, String>(3)?,
            "created_at": row.get::<_, Option<String>>(4)?,
        }))
    })?;

    let mut result = Vec::new();
    for row in rows {
        result.push(row?);
    }
    Ok(result)
}
