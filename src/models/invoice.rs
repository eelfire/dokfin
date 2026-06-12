use rusqlite::Connection;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct InvoiceSummary {
    pub id: String,
    pub invoice_no: String,
    pub customer_name: String,
    pub invoice_date: String,
    pub total_amount: f64,
    pub status: String,
}

pub fn list_all(conn: &Connection) -> anyhow::Result<Vec<InvoiceSummary>> {
    let mut stmt = conn.prepare(
        "SELECT id, invoice_no, customer_name, invoice_date, total_amount, status \
         FROM invoices ORDER BY invoice_date DESC",
    )?;

    let rows = stmt.query_map([], |row| {
        Ok(InvoiceSummary {
            id: row.get(0)?,
            invoice_no: row.get(1)?,
            customer_name: row.get(2)?,
            invoice_date: row.get(3)?,
            total_amount: row.get(4)?,
            status: row.get(5)?,
        })
    })?;

    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}
