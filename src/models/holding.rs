use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use anyhow::Context;

use crate::core::errors::DokfinError;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Holding {
    pub id: String,
    pub entity_id: Option<String>,
    #[serde(rename = "type")]
    pub holding_type: String,
    pub symbol: Option<String>,
    pub name: String,
    pub quantity: Option<f64>,
    pub avg_price: Option<f64>,
    pub buy_date: Option<String>,
    pub broker: Option<String>,
    pub owner_entity_id: Option<String>,
    pub ownership_type: String,
    pub joint_owners_json: Option<String>,
    pub goal_id: Option<String>,
    pub created_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct HoldingValue {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub holding_type: String,
    pub quantity: Option<f64>,
    pub avg_price: Option<f64>,
    pub current_price: Option<f64>,
    pub total_value: Option<f64>,
    pub unrealized_pnl: Option<f64>,
    pub broker: Option<String>,
}

pub fn create(conn: &Connection, holding: &Holding) -> anyhow::Result<()> {
    let exists: bool = conn
        .query_row(
            "SELECT COUNT(*) > 0 FROM holdings WHERE id = ?1",
            params![holding.id],
            |row| row.get(0),
        )
        .unwrap_or(false);

    if exists {
        return Err(DokfinError::AlreadyExists(format!(
            "Holding '{}' already exists",
            holding.name
        ))
        .into());
    }

    conn.execute(
        "INSERT INTO holdings (id, entity_id, type, symbol, name, quantity, avg_price, buy_date, broker, \
         owner_entity_id, ownership_type, joint_owners_json, goal_id) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
        params![
            holding.id,
            holding.entity_id,
            holding.holding_type,
            holding.symbol,
            holding.name,
            holding.quantity,
            holding.avg_price,
            holding.buy_date,
            holding.broker,
            holding.owner_entity_id,
            holding.ownership_type,
            holding.joint_owners_json,
            holding.goal_id,
        ],
    )
    .context("Failed to create holding")?;

    Ok(())
}

pub fn get(conn: &Connection, id: &str) -> anyhow::Result<Holding> {
    conn.query_row(
        "SELECT id, entity_id, type, symbol, name, quantity, avg_price, buy_date, broker, \
         owner_entity_id, ownership_type, joint_owners_json, goal_id, created_at \
         FROM holdings WHERE id = ?1 AND archived_at IS NULL",
        params![id],
        |row| {
            Ok(Holding {
                id: row.get(0)?,
                entity_id: row.get(1)?,
                holding_type: row.get(2)?,
                symbol: row.get(3)?,
                name: row.get(4)?,
                quantity: row.get(5)?,
                avg_price: row.get(6)?,
                buy_date: row.get(7)?,
                broker: row.get(8)?,
                owner_entity_id: row.get(9)?,
                ownership_type: row.get(10)?,
                joint_owners_json: row.get(11)?,
                goal_id: row.get(12)?,
                created_at: row.get(13)?,
            })
        },
    )
    .map_err(|_| DokfinError::NotFound(format!("Holding '{id}' not found")).into())
}

pub fn list_by_entity(conn: &Connection, entity_id: &str) -> anyhow::Result<Vec<Holding>> {
    let mut stmt = conn.prepare(
        "SELECT id, entity_id, type, symbol, name, quantity, avg_price, buy_date, broker, \
         owner_entity_id, ownership_type, joint_owners_json, goal_id, created_at \
         FROM holdings WHERE entity_id = ?1 AND type != 'fd' AND archived_at IS NULL ORDER BY type, name",
    )?;

    let rows = stmt.query_map(params![entity_id], |row| {
        Ok(Holding {
            id: row.get(0)?,
            entity_id: row.get(1)?,
            holding_type: row.get(2)?,
            symbol: row.get(3)?,
            name: row.get(4)?,
            quantity: row.get(5)?,
            avg_price: row.get(6)?,
            buy_date: row.get(7)?,
            broker: row.get(8)?,
            owner_entity_id: row.get(9)?,
            ownership_type: row.get(10)?,
            joint_owners_json: row.get(11)?,
            goal_id: row.get(12)?,
            created_at: row.get(13)?,
        })
    })?;

    let mut result = Vec::new();
    for row in rows {
        result.push(row?);
    }
    Ok(result)
}

pub fn list_all(conn: &Connection) -> anyhow::Result<Vec<Holding>> {
    let mut stmt = conn.prepare(
        "SELECT id, entity_id, type, symbol, name, quantity, avg_price, buy_date, broker, \
         owner_entity_id, ownership_type, joint_owners_json, goal_id, created_at \
         FROM holdings WHERE archived_at IS NULL ORDER BY type, name",
    )?;

    let rows = stmt.query_map([], |row| {
        Ok(Holding {
            id: row.get(0)?,
            entity_id: row.get(1)?,
            holding_type: row.get(2)?,
            symbol: row.get(3)?,
            name: row.get(4)?,
            quantity: row.get(5)?,
            avg_price: row.get(6)?,
            buy_date: row.get(7)?,
            broker: row.get(8)?,
            owner_entity_id: row.get(9)?,
            ownership_type: row.get(10)?,
            joint_owners_json: row.get(11)?,
            goal_id: row.get(12)?,
            created_at: row.get(13)?,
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
    holding_type: Option<&str>,
    entity_id: Option<&str>,
    symbol: Option<&str>,
    quantity: Option<f64>,
    avg_price: Option<f64>,
    buy_date: Option<&str>,
    broker: Option<&str>,
) -> anyhow::Result<()> {
    let updated = conn.execute(
        "UPDATE holdings SET \
         name = COALESCE(?1, name), \
         type = COALESCE(?2, type), \
         entity_id = COALESCE(?3, entity_id), \
         symbol = COALESCE(?4, symbol), \
         quantity = COALESCE(?5, quantity), \
         avg_price = COALESCE(?6, avg_price), \
         buy_date = COALESCE(?7, buy_date), \
         broker = COALESCE(?8, broker) \
         WHERE id = ?9 AND archived_at IS NULL",
        params![name, holding_type, entity_id, symbol, quantity, avg_price, buy_date, broker, id],
    )?;

    if updated == 0 {
        return Err(DokfinError::NotFound(format!("Holding '{id}' not found")).into());
    }
    Ok(())
}

pub fn delete(conn: &Connection, id: &str) -> anyhow::Result<()> {
    let updated = conn.execute(
        "UPDATE holdings SET archived_at = datetime('now') WHERE id = ?1 AND archived_at IS NULL",
        params![id],
    )?;

    if updated == 0 {
        return Err(DokfinError::NotFound(format!("Holding '{id}' not found")).into());
    }
    Ok(())
}
