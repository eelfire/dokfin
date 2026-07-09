use rusqlite::{Connection, params};
use serde::Serialize;
use anyhow::Context;

use crate::core::errors::DokfinError;

#[derive(Debug, Serialize)]
pub struct FamilyMember {
    pub id: String,
    pub entity_id: Option<String>,
    pub name: String,
    pub pan: Option<String>,
    pub dob: Option<String>,
    pub relation: String,
    pub status: String,
    pub created_at: Option<String>,
}

pub fn create(conn: &Connection, member: &FamilyMember) -> anyhow::Result<()> {
    let exists: bool = conn
        .query_row(
            "SELECT COUNT(*) > 0 FROM family_members WHERE id = ?1",
            params![member.id],
            |row| row.get(0),
        )
        .unwrap_or(false);

    if exists {
        return Err(DokfinError::AlreadyExists(format!(
            "Family member '{}' already exists",
            member.name
        ))
        .into());
    }

    conn.execute(
        "INSERT INTO family_members (id, entity_id, name, pan, dob, relation, status) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            member.id,
            member.entity_id,
            member.name,
            member.pan,
            member.dob,
            member.relation,
            member.status,
        ],
    )
    .context("Failed to create family member")?;

    Ok(())
}

pub fn get(conn: &Connection, id: &str) -> anyhow::Result<FamilyMember> {
    conn.query_row(
        "SELECT id, entity_id, name, pan, dob, relation, status, created_at \
         FROM family_members WHERE id = ?1 AND archived_at IS NULL",
        params![id],
        |row| {
            Ok(FamilyMember {
                id: row.get(0)?,
                entity_id: row.get(1)?,
                name: row.get(2)?,
                pan: row.get(3)?,
                dob: row.get(4)?,
                relation: row.get(5)?,
                status: row.get(6)?,
                created_at: row.get(7)?,
            })
        },
    )
    .map_err(|_| DokfinError::NotFound(format!("Family member '{id}' not found")).into())
}

pub fn list_all(conn: &Connection) -> anyhow::Result<Vec<FamilyMember>> {
    let mut stmt = conn.prepare(
        "SELECT id, entity_id, name, pan, dob, relation, status, created_at \
         FROM family_members WHERE archived_at IS NULL ORDER BY name",
    )?;

    let rows = stmt.query_map([], |row| {
        Ok(FamilyMember {
            id: row.get(0)?,
            entity_id: row.get(1)?,
            name: row.get(2)?,
            pan: row.get(3)?,
            dob: row.get(4)?,
            relation: row.get(5)?,
            status: row.get(6)?,
            created_at: row.get(7)?,
        })
    })?;

    let mut result = Vec::new();
    for row in rows {
        result.push(row?);
    }
    Ok(result)
}

pub fn update_status(conn: &Connection, id: &str, status: &str) -> anyhow::Result<()> {
    let updated = conn.execute(
        "UPDATE family_members SET status = ?1 WHERE id = ?2",
        params![status, id],
    )?;

    if updated == 0 {
        return Err(DokfinError::NotFound(format!("Family member '{id}' not found")).into());
    }
    Ok(())
}

pub fn update(
    conn: &Connection,
    id: &str,
    name: Option<&str>,
    entity_id: Option<&str>,
    pan: Option<&str>,
    dob: Option<&str>,
    relation: Option<&str>,
) -> anyhow::Result<()> {
    let updated = conn.execute(
        "UPDATE family_members SET \
         name = COALESCE(?1, name), \
         entity_id = COALESCE(?2, entity_id), \
         pan = COALESCE(?3, pan), \
         dob = COALESCE(?4, dob), \
         relation = COALESCE(?5, relation) \
         WHERE id = ?6 AND archived_at IS NULL",
        params![name, entity_id, pan, dob, relation, id],
    )?;

    if updated == 0 {
        return Err(DokfinError::NotFound(format!("Family member '{id}' not found")).into());
    }
    Ok(())
}

pub fn delete(conn: &Connection, id: &str) -> anyhow::Result<()> {
    let updated = conn.execute(
        "UPDATE family_members SET archived_at = datetime('now') WHERE id = ?1 AND archived_at IS NULL",
        params![id],
    )?;

    if updated == 0 {
        return Err(DokfinError::NotFound(format!("Family member '{id}' not found")).into());
    }
    Ok(())
}
