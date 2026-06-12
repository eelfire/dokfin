use rusqlite::{Connection, params};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct GoldHolding {
    pub id: String,
    pub entity_id: Option<String>,
    pub form: String,
    pub owner_entity_id: Option<String>,
    pub description: Option<String>,
    pub grams: f64,
    pub purity: String,
    pub gold_rate_per_gram_on_date: Option<f64>,
    pub making_charges: f64,
    pub making_charges_percent: f64,
    pub gst_on_making: f64,
    pub total_paid: Option<f64>,
    pub buy_date: Option<String>,
    pub pledged: bool,
    pub location: Option<String>,
    pub streedhan: bool,
    pub created_at: Option<String>,
}

pub fn list_all(conn: &Connection) -> anyhow::Result<Vec<GoldHolding>> {
    let mut stmt = conn.prepare(
        "SELECT id, entity_id, form, owner_entity_id, description, grams, purity, \
         gold_rate_per_gram_on_date, making_charges, making_charges_percent, gst_on_making, \
         total_paid, buy_date, pledged, location, streedhan, created_at \
         FROM gold_holdings ORDER BY grams DESC",
    )?;

    let rows = stmt.query_map([], |row| {
        Ok(GoldHolding {
            id: row.get(0)?,
            entity_id: row.get(1)?,
            form: row.get(2)?,
            owner_entity_id: row.get(3)?,
            description: row.get(4)?,
            grams: row.get(5)?,
            purity: row.get(6)?,
            gold_rate_per_gram_on_date: row.get(7)?,
            making_charges: row.get(8)?,
            making_charges_percent: row.get(9)?,
            gst_on_making: row.get(10)?,
            total_paid: row.get(11)?,
            buy_date: row.get(12)?,
            pledged: row.get::<_, i32>(13)? != 0,
            location: row.get(14)?,
            streedhan: row.get::<_, i32>(15)? != 0,
            created_at: row.get(16)?,
        })
    })?;

    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn list_by_owner(conn: &Connection, owner_id: &str) -> anyhow::Result<Vec<GoldHolding>> {
    let mut stmt = conn.prepare(
        "SELECT id, entity_id, form, owner_entity_id, description, grams, purity, \
         gold_rate_per_gram_on_date, making_charges, making_charges_percent, gst_on_making, \
         total_paid, buy_date, pledged, location, streedhan, created_at \
         FROM gold_holdings WHERE owner_entity_id = ?1 ORDER BY grams DESC",
    )?;

    let rows = stmt.query_map(params![owner_id], |row| {
        Ok(GoldHolding {
            id: row.get(0)?,
            entity_id: row.get(1)?,
            form: row.get(2)?,
            owner_entity_id: row.get(3)?,
            description: row.get(4)?,
            grams: row.get(5)?,
            purity: row.get(6)?,
            gold_rate_per_gram_on_date: row.get(7)?,
            making_charges: row.get(8)?,
            making_charges_percent: row.get(9)?,
            gst_on_making: row.get(10)?,
            total_paid: row.get(11)?,
            buy_date: row.get(12)?,
            pledged: row.get::<_, i32>(13)? != 0,
            location: row.get(14)?,
            streedhan: row.get::<_, i32>(15)? != 0,
            created_at: row.get(16)?,
        })
    })?;

    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}
