use rusqlite::{Connection, params};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct BudgetSummary {
    pub id: String,
    pub name: String,
    pub period_type: String,
    pub total_limit: f64,
    pub actual_total: f64,
    pub variance: f64,
}

pub fn list_all(conn: &Connection) -> anyhow::Result<Vec<BudgetSummary>> {
    let mut stmt = conn.prepare(
        "SELECT b.id, b.name, b.period_type, b.total_limit, \
         COALESCE(SUM(ba.amount), 0.0) as actual_total \
         FROM budgets b \
         LEFT JOIN budget_categories bc ON bc.budget_id = b.id \
         LEFT JOIN budget_actuals ba ON ba.budget_category_id = bc.id \
         WHERE b.archived_at IS NULL \
         GROUP BY b.id, b.name, b.period_type, b.total_limit \
         ORDER BY b.start_date DESC",
    )?;

    let rows = stmt.query_map([], |row| {
        let limit: f64 = row.get(3)?;
        let actual: f64 = row.get(4)?;
        Ok(BudgetSummary {
            id: row.get(0)?,
            name: row.get(1)?,
            period_type: row.get(2)?,
            total_limit: limit,
            actual_total: actual,
            variance: limit - actual,
        })
    })?;

    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn track_budget(conn: &Connection, budget_id: &str) -> anyhow::Result<Vec<serde_json::Value>> {
    let mut stmt = conn.prepare(
        "SELECT bc.id, bc.name, bc.category_limit, \
         COALESCE(SUM(ba.amount), 0.0) as actual \
         FROM budgets b \
         LEFT JOIN budget_categories bc ON bc.budget_id = b.id \
         LEFT JOIN budget_actuals ba ON ba.budget_category_id = bc.id \
         WHERE b.id = ?1 \
         GROUP BY bc.id, bc.name, bc.category_limit \
         ORDER BY bc.name",
    )?;

    let rows = stmt.query_map(params![budget_id], |row| {
        let category_id: Option<String> = row.get(0)?;
        let name: Option<String> = row.get(1)?;
        let limit: Option<f64> = row.get(2)?;
        let actual: f64 = row.get(3)?;
        let limit_val = limit.unwrap_or(0.0);
        Ok(serde_json::json!({
            "category_id": category_id,
            "name": name,
            "limit": limit_val,
            "actual": actual,
            "variance": limit_val - actual,
        }))
    })?;

    Ok(rows.collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .filter(|row| row["category_id"].is_string())
        .collect())
}
