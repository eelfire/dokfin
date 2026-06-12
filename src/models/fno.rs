use rusqlite::{Connection, params};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct FnoPosition {
    pub id: String,
    pub entity_id: Option<String>,
    pub symbol: String,
    pub instrument: String,
    pub strike: Option<f64>,
    pub expiry: String,
    pub quantity: i64,
    pub buy_price: Option<f64>,
    pub buy_date: Option<String>,
    pub current_price: Option<f64>,
    pub status: String,
    pub created_at: Option<String>,
}

pub fn list_active(conn: &Connection, entity_id: &str) -> anyhow::Result<Vec<FnoPosition>> {
    let mut stmt = conn.prepare(
        "SELECT id, entity_id, symbol, instrument, strike, expiry, quantity, buy_price, buy_date, \
         current_price, status, created_at \
         FROM fno_positions WHERE entity_id = ?1 AND status = 'active' ORDER BY expiry",
    )?;

    let rows = stmt.query_map(params![entity_id], |row| {
        Ok(FnoPosition {
            id: row.get(0)?,
            entity_id: row.get(1)?,
            symbol: row.get(2)?,
            instrument: row.get(3)?,
            strike: row.get(4)?,
            expiry: row.get(5)?,
            quantity: row.get(6)?,
            buy_price: row.get(7)?,
            buy_date: row.get(8)?,
            current_price: row.get(9)?,
            status: row.get(10)?,
            created_at: row.get(11)?,
        })
    })?;

    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn list_all(conn: &Connection) -> anyhow::Result<Vec<FnoPosition>> {
    let mut stmt = conn.prepare(
        "SELECT id, entity_id, symbol, instrument, strike, expiry, quantity, buy_price, buy_date, \
         current_price, status, created_at \
         FROM fno_positions ORDER BY status, expiry",
    )?;

    let rows = stmt.query_map([], |row| {
        Ok(FnoPosition {
            id: row.get(0)?,
            entity_id: row.get(1)?,
            symbol: row.get(2)?,
            instrument: row.get(3)?,
            strike: row.get(4)?,
            expiry: row.get(5)?,
            quantity: row.get(6)?,
            buy_price: row.get(7)?,
            buy_date: row.get(8)?,
            current_price: row.get(9)?,
            status: row.get(10)?,
            created_at: row.get(11)?,
        })
    })?;

    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn exit_position(conn: &Connection, id: &str, exit_price: f64) -> anyhow::Result<()> {
    conn.execute(
        "UPDATE fno_positions SET current_price = ?1, status = 'exited' WHERE id = ?2",
        params![exit_price, id],
    )?;
    Ok(())
}
