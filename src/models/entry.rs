use rusqlite::{Connection, ToSql};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct Entry {
    pub id: i64,
    pub book_id: String,
    pub date: String,
    pub narration: String,
    pub created_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct EntrySummary {
    pub id: i64,
    pub book_id: String,
    pub date: String,
    pub narration: String,
    pub line_count: i64,
    pub total_amount: f64,
}

pub fn list_by_book(
    conn: &Connection,
    book_id: &str,
    from_date: Option<&str>,
    to_date: Option<&str>,
    limit: Option<i64>,
) -> anyhow::Result<Vec<EntrySummary>> {
    let mut sql = String::from(
        "SELECT e.id, e.book_id, e.date, e.narration, \
         COUNT(el.id) as line_count, \
         COALESCE(SUM(CASE WHEN el.side = 'debit' THEN el.amount ELSE 0 END), 0.0) as total_amount \
         FROM entries e LEFT JOIN entry_lines el ON el.entry_id = e.id \
         WHERE e.book_id = ?",
    );

    // Build the placeholder count and bound values together so every combination of
    // optional filters produces a SQL string whose `?` count matches params exactly
    // (the previous version hardcoded ?2/?3/?4 independently of which branch actually
    // bound them, so e.g. limit-only calls — every unfiltered `entry list` — crashed
    // with "Wrong number of parameters").
    let mut bound: Vec<Box<dyn ToSql>> = vec![Box::new(book_id.to_string())];

    if let Some(from) = from_date {
        sql.push_str(" AND e.date >= ?");
        bound.push(Box::new(from.to_string()));
    }
    if let Some(to) = to_date {
        sql.push_str(" AND e.date <= ?");
        bound.push(Box::new(to.to_string()));
    }
    sql.push_str(" GROUP BY e.id ORDER BY e.date DESC, e.id DESC");
    if let Some(lim) = limit {
        sql.push_str(" LIMIT ?");
        bound.push(Box::new(lim));
    }

    let mut stmt = conn.prepare(&sql)?;
    let param_refs: Vec<&dyn ToSql> = bound.iter().map(|b| b.as_ref()).collect();

    let rows = stmt
        .query_map(param_refs.as_slice(), |row| {
            Ok(EntrySummary {
                id: row.get(0)?,
                book_id: row.get(1)?,
                date: row.get(2)?,
                narration: row.get(3)?,
                line_count: row.get(4)?,
                total_amount: row.get(5)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(rows)
}
