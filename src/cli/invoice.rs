use clap::{Args, Subcommand};
use crate::core::output::OutputFormat;

#[derive(Args)]
pub struct InvoiceCmd {
    #[command(subcommand)]
    pub subcommand: InvoiceSubCmd,
}

#[derive(Subcommand)]
pub enum InvoiceSubCmd {
    #[command(about = "Create a new invoice")]
    Create(InvoiceCreateArgs),

    #[command(about = "List invoices")]
    List(InvoiceListArgs),

    #[command(about = "List pending (unpaid) invoices")]
    Pending,

    #[command(about = "Get invoice details")]
    Get(InvoiceGetArgs),
}

#[derive(Args)]
pub struct InvoiceCreateArgs {
    #[arg(long)]
    pub id: String,

    #[arg(long)]
    pub invoice_no: String,

    #[arg(long = "book")]
    pub book_id: String,

    #[arg(long)]
    pub customer: String,

    #[arg(long)]
    pub customer_gstin: Option<String>,

    #[arg(long)]
    pub date: String,

    #[arg(long)]
    pub due_date: Option<String>,

    #[arg(long, value_delimiter = ',')]
    pub items: Vec<String>,
}

#[derive(Args, Default)]
pub struct InvoiceListArgs {
    #[arg(long)]
    pub customer: Option<String>,

    #[arg(long)]
    pub status: Option<String>,
}

#[derive(Args)]
pub struct InvoiceGetArgs {
    pub id: String,
}

fn parse_items(items: &[String]) -> anyhow::Result<Vec<(String, String, f64, f64, f64)>> {
    items.iter().map(|item| {
        let parts: Vec<&str> = item.splitn(5, ':').collect();
        if parts.len() != 5 {
            anyhow::bail!("Invalid item format '{}'. Expected 'desc:hsn:quantity:rate:gst_rate'", item);
        }
        let desc = parts[0].to_string();
        let hsn = parts[1].to_string();
        let qty: f64 = parts[2].parse()?;
        let rate: f64 = parts[3].parse()?;
        let gst: f64 = parts[4].parse()?;
        Ok((desc, hsn, qty, rate, gst))
    }).collect()
}

pub fn run(cmd: InvoiceSubCmd, format: &OutputFormat, conn: &rusqlite::Connection) -> anyhow::Result<()> {
    let mut stdout = std::io::stdout();
    use rusqlite::params;

    match cmd {
        InvoiceSubCmd::Create(args) => {
            let items = parse_items(&args.items)?;
            let mut total = 0.0;
            for (_desc, _hsn, qty, rate, gst) in &items {
                let taxable = qty * rate;
                let cgst = taxable * gst / 100.0;
                let sgst = taxable * gst / 100.0;
                total += taxable + cgst + sgst;
            }

            conn.execute(
                "INSERT INTO invoices (id, invoice_no, customer_name, customer_gstin, book_id, invoice_date, due_date, total_amount, status) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 'pending')",
                params![args.id, args.invoice_no, args.customer, args.customer_gstin, args.book_id, args.date, args.due_date, total],
            )?;

            for (i, (desc, hsn, qty, rate, gst)) in items.iter().enumerate() {
                let taxable = qty * rate;
                let cgst = taxable * gst / 100.0;
                let sgst = taxable * gst / 100.0;
                let amount = taxable + cgst + sgst;
                conn.execute(
                    "INSERT INTO invoice_items (invoice_id, description, hsn_code, quantity, rate, taxable_value, cgst_percent, sgst_percent, amount) \
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                    params![args.id, desc, hsn, qty, rate, taxable, gst, gst, amount],
                )?;
                let _ = i;
            }

            format.write_message(&mut stdout, &format!("Invoice {} created (₹{:.2})", args.invoice_no, total))?;
        }
        InvoiceSubCmd::List(args) => {
            let mut sql = String::from(
                "SELECT id, invoice_no, customer_name, invoice_date, total_amount, status FROM invoices WHERE 1=1"
            );
            let mut param_values: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();
            if let Some(ref c) = args.customer {
                sql.push_str(" AND customer_name = ?");
                param_values.push(Box::new(c.clone()));
            }
            if let Some(ref s) = args.status {
                sql.push_str(" AND status = ?");
                param_values.push(Box::new(s.clone()));
            }
            sql.push_str(" ORDER BY invoice_date DESC");

            let mut stmt = conn.prepare(&sql)?;
            let params_refs: Vec<&dyn rusqlite::types::ToSql> = param_values.iter().map(|p| p.as_ref()).collect();
            let rows = stmt.query_map(rusqlite::params_from_iter(params_refs), |row| {
                Ok(serde_json::json!({
                    "id": row.get::<_, String>(0)?,
                    "invoice_no": row.get::<_, String>(1)?,
                    "customer_name": row.get::<_, String>(2)?,
                    "invoice_date": row.get::<_, String>(3)?,
                    "total_amount": row.get::<_, f64>(4)?,
                    "status": row.get::<_, String>(5)?,
                }))
            })?;

            let results: Vec<serde_json::Value> = rows.collect::<Result<Vec<_>, _>>()?;
            format.write_raw_json(&mut stdout, &serde_json::Value::Array(results))?;
        }
        InvoiceSubCmd::Pending => {
            let mut stmt = conn.prepare(
                "SELECT id, invoice_no, customer_name, invoice_date, due_date, total_amount \
                 FROM invoices WHERE status = 'pending' ORDER BY due_date",
            )?;
            let rows = stmt.query_map([], |row| {
                Ok(serde_json::json!({
                    "id": row.get::<_, String>(0)?,
                    "invoice_no": row.get::<_, String>(1)?,
                    "customer": row.get::<_, String>(2)?,
                    "date": row.get::<_, String>(3)?,
                    "due_date": row.get::<_, Option<String>>(4)?,
                    "amount": row.get::<_, f64>(5)?,
                }))
            })?;
            let results: Vec<serde_json::Value> = rows.collect::<Result<Vec<_>, _>>()?;
            format.write_raw_json(&mut stdout, &serde_json::Value::Array(results))?;
        }
        InvoiceSubCmd::Get(args) => {
            let invoice = conn.query_row(
                "SELECT i.id, i.invoice_no, i.customer_name, i.customer_gstin, i.invoice_date, \
                 i.due_date, i.total_amount, i.status \
                 FROM invoices i WHERE i.id = ?1",
                params![args.id],
                |row| {
                    Ok(serde_json::json!({
                        "id": row.get::<_, String>(0)?,
                        "invoice_no": row.get::<_, String>(1)?,
                        "customer_name": row.get::<_, String>(2)?,
                        "customer_gstin": row.get::<_, Option<String>>(3)?,
                        "invoice_date": row.get::<_, String>(4)?,
                        "due_date": row.get::<_, Option<String>>(5)?,
                        "total_amount": row.get::<_, f64>(6)?,
                        "status": row.get::<_, String>(7)?,
                    }))
                },
            )?;

            let mut stmt = conn.prepare(
                "SELECT description, hsn_code, quantity, rate, taxable_value, cgst_percent, sgst_percent, amount \
                 FROM invoice_items WHERE invoice_id = ?1",
            )?;
            let items_rows = stmt.query_map(params![args.id], |row| {
                Ok(serde_json::json!({
                    "description": row.get::<_, String>(0)?,
                    "hsn": row.get::<_, Option<String>>(1)?,
                    "quantity": row.get::<_, f64>(2)?,
                    "rate": row.get::<_, f64>(3)?,
                    "taxable": row.get::<_, Option<f64>>(4)?,
                    "cgst_pct": row.get::<_, f64>(5)?,
                    "sgst_pct": row.get::<_, f64>(6)?,
                    "amount": row.get::<_, f64>(7)?,
                }))
            })?;
            let items: Vec<serde_json::Value> = items_rows.collect::<Result<Vec<_>, _>>()?;

            let mut result = invoice;
            result["items"] = serde_json::Value::Array(items);
            format.write_raw_json(&mut stdout, &result)?;
        }
    }
    Ok(())
}
