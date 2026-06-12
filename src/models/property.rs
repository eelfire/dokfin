use rusqlite::Connection;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct PropertySummary {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub property_type: String,
    pub address: Option<String>,
    pub buy_price: Option<f64>,
    pub current_value: Option<f64>,
}

pub fn list_all(conn: &Connection) -> anyhow::Result<Vec<PropertySummary>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, type, address, buy_price, current_value FROM properties ORDER BY type, name",
    )?;

    let rows = stmt.query_map([], |row| {
        Ok(PropertySummary {
            id: row.get(0)?,
            name: row.get(1)?,
            property_type: row.get(2)?,
            address: row.get(3)?,
            buy_price: row.get(4)?,
            current_value: row.get(5)?,
        })
    })?;

    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}
