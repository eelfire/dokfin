use rusqlite::{Connection, params};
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
pub struct EntryWithLines {
    pub id: i64,
    pub book_id: String,
    pub date: String,
    pub narration: String,
    pub is_reversal: bool,
    pub lines: Vec<EntryLine>,
    pub created_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct EntryLine {
    pub id: i64,
    pub account_id: String,
    pub amount: f64,
    pub side: String,
    pub tds_section: Option<String>,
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
         COALESCE(SUM(el.amount), 0.0) as total_amount \
         FROM entries e LEFT JOIN entry_lines el ON el.entry_id = e.id \
         WHERE e.book_id = ?1",
    );

    if from_date.is_some() {
        sql.push_str(" AND e.date >= ?2");
    }
    if to_date.is_some() {
        sql.push_str(" AND e.date <= ?3");
    }
    sql.push_str(" GROUP BY e.id ORDER BY e.date DESC, e.id DESC");

    if limit.is_some() {
        sql.push_str(" LIMIT ?4");
    }

    let mut stmt = conn.prepare(&sql)?;

    let map_fn = |row: &rusqlite::Row| -> rusqlite::Result<EntrySummary> {
        Ok(EntrySummary {
            id: row.get(0)?,
            book_id: row.get(1)?,
            date: row.get(2)?,
            narration: row.get(3)?,
            line_count: row.get(4)?,
            total_amount: row.get(5)?,
        })
    };

    let rows: Vec<EntrySummary> = if let (Some(from), Some(to), Some(lim)) = (from_date, to_date, limit) {
        stmt.query_map(params![book_id, from, to, lim], map_fn)?
            .collect::<Result<Vec<_>, _>>()?
    } else if let (Some(from), Some(to), None) = (from_date, to_date, limit) {
        stmt.query_map(params![book_id, from, to], map_fn)?
            .collect::<Result<Vec<_>, _>>()?
    } else {
        stmt.query_map(params![book_id], map_fn)?
            .collect::<Result<Vec<_>, _>>()?
    };

    Ok(rows)
}

pub fn get_entry_with_lines(conn: &Connection, entry_id: i64) -> anyhow::Result<EntryWithLines> {
    let entry = conn.query_row(
        "SELECT id, book_id, date, narration, is_reversal, created_at FROM entries WHERE id = ?1",
        params![entry_id],
        |row| {
            Ok(EntryWithLines {
                id: row.get(0)?,
                book_id: row.get(1)?,
                date: row.get(2)?,
                narration: row.get(3)?,
                is_reversal: row.get(4)?,
                lines: Vec::new(),
                created_at: row.get(5)?,
            })
        },
    )?;

    let mut line_stmt = conn.prepare(
        "SELECT id, account_id, amount, side, tds_section FROM entry_lines WHERE entry_id = ?1",
    )?;

    let lines = line_stmt
        .query_map(params![entry_id], |row| {
            Ok(EntryLine {
                id: row.get(0)?,
                account_id: row.get(1)?,
                amount: row.get(2)?,
                side: row.get(3)?,
                tds_section: row.get(4)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(EntryWithLines {
        lines,
        ..entry
    })
}
