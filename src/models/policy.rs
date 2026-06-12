use rusqlite::{Connection, params};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct PolicyInfo {
    pub id: String,
    pub entity_id: Option<String>,
    #[serde(rename = "type")]
    pub policy_type: String,
    pub provider: String,
    pub policy_no: String,
    pub sum_assured: Option<f64>,
    pub premium: f64,
    pub premium_frequency: String,
    pub start_date: String,
    pub maturity_date: Option<String>,
    pub nominee_name: Option<String>,
    pub nominee_relation: Option<String>,
    pub status: String,
}

pub fn list_all(conn: &Connection) -> anyhow::Result<Vec<PolicyInfo>> {
    let mut stmt = conn.prepare(
        "SELECT id, entity_id, type, provider, policy_no, sum_assured, premium, premium_frequency, \
         start_date, maturity_date, nominee_name, nominee_relation, status \
         FROM policies ORDER BY type, provider",
    )?;

    let rows = stmt.query_map([], |row| {
        Ok(PolicyInfo {
            id: row.get(0)?,
            entity_id: row.get(1)?,
            policy_type: row.get(2)?,
            provider: row.get(3)?,
            policy_no: row.get(4)?,
            sum_assured: row.get(5)?,
            premium: row.get(6)?,
            premium_frequency: row.get(7)?,
            start_date: row.get(8)?,
            maturity_date: row.get(9)?,
            nominee_name: row.get(10)?,
            nominee_relation: row.get(11)?,
            status: row.get(12)?,
        })
    })?;

    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn premium_due(conn: &Connection, months: i64) -> anyhow::Result<Vec<serde_json::Value>> {
    let mut stmt = conn.prepare(
        "SELECT pp.id, pp.policy_id, p.provider, p.policy_no, pp.due_date, pp.amount, pp.status, p.type \
         FROM premium_payments pp \
         JOIN policies p ON pp.policy_id = p.id \
         WHERE pp.status = 'pending' \
         AND pp.due_date <= date('now', '+' || ?1 || ' days') \
         ORDER BY pp.due_date",
    )?;

    let rows = stmt.query_map(params![months * 30], |row| {
        Ok(serde_json::json!({
            "id": row.get::<_, i64>(0)?,
            "policy_id": row.get::<_, String>(1)?,
            "provider": row.get::<_, String>(2)?,
            "policy_no": row.get::<_, String>(3)?,
            "due_date": row.get::<_, String>(4)?,
            "amount": row.get::<_, f64>(5)?,
            "status": row.get::<_, String>(6)?,
            "policy_type": row.get::<_, String>(7)?,
        }))
    })?;

    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn list_by_entity(conn: &Connection, entity_id: &str) -> anyhow::Result<Vec<PolicyInfo>> {
    let mut stmt = conn.prepare(
        "SELECT id, entity_id, type, provider, policy_no, sum_assured, premium, premium_frequency, \
         start_date, maturity_date, nominee_name, nominee_relation, status \
         FROM policies WHERE entity_id = ?1 OR premium_payer_entity_id = ?1 ORDER BY type",
    )?;

    let rows = stmt.query_map(params![entity_id], |row| {
        Ok(PolicyInfo {
            id: row.get(0)?,
            entity_id: row.get(1)?,
            policy_type: row.get(2)?,
            provider: row.get(3)?,
            policy_no: row.get(4)?,
            sum_assured: row.get(5)?,
            premium: row.get(6)?,
            premium_frequency: row.get(7)?,
            start_date: row.get(8)?,
            maturity_date: row.get(9)?,
            nominee_name: row.get(10)?,
            nominee_relation: row.get(11)?,
            status: row.get(12)?,
        })
    })?;

    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}
