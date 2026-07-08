use rusqlite::{Connection, params};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct ExpenseSplit {
    pub id: String, pub name: String, pub total_amount: f64,
    pub paid_by: String, pub date: String, pub status: String,
}

pub fn create(
    conn: &Connection,
    id: &str,
    name: &str,
    total_amount: f64,
    paid_by: &str,
    date: &str,
    members: &[(String, f64)],
) -> anyhow::Result<()> {
    conn.execute(
        "INSERT INTO expense_splits (id, name, total_amount, paid_by, date) VALUES (?1,?2,?3,?4,?5)",
        params![id, name, total_amount, paid_by, date],
    )?;
    for (member_name, share_amount) in members {
        conn.execute(
            "INSERT INTO expense_split_lines (split_id, member_name, share_amount) VALUES (?1,?2,?3)",
            params![id, member_name, share_amount],
        )?;
    }
    Ok(())
}

pub fn list_all(conn: &Connection) -> anyhow::Result<Vec<ExpenseSplit>> {
    let mut stmt = conn.prepare("SELECT id, name, total_amount, paid_by, date, status FROM expense_splits ORDER BY date DESC")?;
    let rows = stmt.query_map([], |row| Ok(ExpenseSplit {
        id: row.get(0)?, name: row.get(1)?, total_amount: row.get(2)?,
        paid_by: row.get(3)?, date: row.get(4)?, status: row.get(5)?,
    }))?;
    let mut result = Vec::new();
    for row in rows { result.push(row?); }
    Ok(result)
}

pub fn get_lines(conn: &Connection, split_id: &str) -> anyhow::Result<Vec<serde_json::Value>> {
    let mut stmt = conn.prepare("SELECT member_name, share_amount, share_percent, paid FROM expense_split_lines WHERE split_id = ?1 ORDER BY member_name")?;
    let rows = stmt.query_map(params![split_id], |row| Ok(serde_json::json!({
        "member_name": row.get::<_, String>(0)?, "share_amount": row.get::<_, f64>(1)?,
        "share_percent": row.get::<_, Option<i64>>(2)?, "paid": row.get::<_, i32>(3)?,
    })))?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn settle(conn: &Connection, split_id: &str) -> anyhow::Result<()> {
    conn.execute("UPDATE expense_splits SET status = 'settled' WHERE id = ?1", params![split_id])?;
    Ok(())
}

pub fn settlement_report(conn: &Connection) -> anyhow::Result<Vec<serde_json::Value>> {
    let mut stmt = conn.prepare(
        "SELECT esl.member_name, es.paid_by,
                SUM(CASE WHEN es.paid_by != esl.member_name THEN esl.share_amount ELSE 0 END) as owes,
                SUM(CASE WHEN es.paid_by = esl.member_name AND esl.paid = 0 THEN esl.share_amount ELSE 0 END) as owed_to
         FROM expense_split_lines esl
         JOIN expense_splits es ON es.id = esl.split_id
         WHERE es.status != 'settled'
         GROUP BY esl.member_name, es.paid_by"
    )?;
    let rows = stmt.query_map([], |row| Ok(serde_json::json!({
        "member": row.get::<_, String>(0)?, "paid_by": row.get::<_, String>(1)?,
        "owes_to_payer": row.get::<_, f64>(2)?, "payer_owed_by_others": row.get::<_, f64>(3)?,
    })))?;
    let mut result = Vec::new();
    for row in rows { result.push(row?); }
    Ok(result)
}
