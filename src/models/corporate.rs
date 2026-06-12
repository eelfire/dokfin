use rusqlite::{Connection, params};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct CorporateAction {
    pub id: String, pub holding_id: String, pub action_type: String,
    pub ratio: Option<String>, pub ex_date: String, pub applied: i32,
}

pub fn list_all(conn: &Connection) -> anyhow::Result<Vec<CorporateAction>> {
    let mut stmt = conn.prepare("SELECT id, holding_id, action_type, ratio, ex_date, applied FROM corporate_actions ORDER BY ex_date DESC")?;
    let rows = stmt.query_map([], |row| Ok(CorporateAction {
        id: row.get(0)?, holding_id: row.get(1)?, action_type: row.get(2)?,
        ratio: row.get(3)?, ex_date: row.get(4)?, applied: row.get(5)?,
    }))?;
    let mut result = Vec::new();
    for row in rows { result.push(row?); }
    Ok(result)
}

pub fn apply(conn: &Connection, id: &str) -> anyhow::Result<String> {
    let action = conn.query_row(
        "SELECT holding_id, action_type, ratio FROM corporate_actions WHERE id = ?1 AND applied = 0",
        params![id],
        |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get::<_, Option<String>>(2)?)),
    ).map_err(|_| anyhow::anyhow!("Corporate action '{id}' not found or already applied"))?;

    match action.1.as_str() {
        "bonus" => {
            let ratio_parts: Vec<&str> = action.2.as_deref().unwrap_or("1:1").split(':').collect();
            let new_per_old: f64 = ratio_parts.first().and_then(|s| s.parse().ok()).unwrap_or(1.0);
            let old_per_new: f64 = ratio_parts.get(1).and_then(|s| s.parse().ok()).unwrap_or(1.0);
            let factor = new_per_old / old_per_new;
            conn.execute("UPDATE holdings SET quantity = COALESCE(quantity, 0) * ?1 WHERE id = ?2",
                params![1.0 + factor, action.0])?;
        }
        "split" => {
            let ratio_parts: Vec<&str> = action.2.as_deref().unwrap_or("1:1").split(':').collect();
            let factor: f64 = ratio_parts.first().and_then(|s| s.parse().ok()).unwrap_or(1.0);
            conn.execute("UPDATE holdings SET quantity = COALESCE(quantity, 0) * ?1 / ?2, avg_price = COALESCE(avg_price, 0) * ?2 / ?1 WHERE id = ?3",
                params![factor, ratio_parts.get(1).and_then(|s| s.parse::<f64>().ok()).unwrap_or(1.0), action.0])?;
        }
        "dividend" => { /* no quantity change, just mark applied */ }
        _ => {}
    }
    conn.execute("UPDATE corporate_actions SET applied = 1 WHERE id = ?1", params![id])?;
    Ok(format!("Applied {} on {}", action.1, action.0))
}
