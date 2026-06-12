use clap::{Args, Subcommand};
use crate::core::output::OutputFormat;
use crate::models;

#[derive(Args)]
pub struct RealestateCmd {
    #[command(subcommand)]
    pub subcommand: RealestateSubCmd,
}

#[derive(Subcommand)]
pub enum RealestateSubCmd {
    #[command(about = "List properties")]
    List(RealestateListArgs),
    #[command(about = "List rentals")]
    Rentals(RentalListArgs),
    #[command(about = "Show rental payment due report")]
    RentalDue(RentalDueArgs),
}

#[derive(Args, Default)]
pub struct RealestateListArgs {
    #[arg(long)]
    pub r#type: Option<String>,
}

#[derive(Args)]
pub struct RentalListArgs {
    #[arg(long)]
    pub property_id: Option<String>,
}

#[derive(Args)]
pub struct RentalDueArgs {
    #[arg(long, default_value = "3")]
    pub months: i64,
}

pub fn run(cmd: RealestateSubCmd, format: &OutputFormat, conn: &rusqlite::Connection) -> anyhow::Result<()> {
    let mut stdout = std::io::stdout();

    match cmd {
        RealestateSubCmd::List(_) => {
            let props = models::property::list_all(conn)?;
            format.write(&mut stdout, &props, None)?;
        }
        RealestateSubCmd::Rentals(args) => {
            let rows: Vec<serde_json::Value> = if let Some(pid) = &args.property_id {
                let mut stmt = conn.prepare("SELECT r.id, r.tenant_name, r.monthly_rent, r.start_date, r.end_date, r.security_deposit, p.name FROM rentals r JOIN properties p ON p.id = r.property_id WHERE r.property_id = ?1")?;
                let mapped = stmt.query_map(rusqlite::params![pid], |row| Ok(serde_json::json!({
                    "id": row.get::<_, String>(0)?, "tenant": row.get::<_, String>(1)?,
                    "monthly_rent": row.get::<_, f64>(2)?, "start_date": row.get::<_, String>(3)?,
                    "end_date": row.get::<_, Option<String>>(4)?, "security_deposit": row.get::<_, Option<f64>>(5)?,
                    "property": row.get::<_, String>(6)?,
                })))?;
                let mut v = Vec::new();
                for r in mapped { v.push(r?); }
                v
            } else {
                let mut stmt = conn.prepare("SELECT r.id, r.tenant_name, r.monthly_rent, r.start_date, r.end_date, r.security_deposit, p.name FROM rentals r JOIN properties p ON p.id = r.property_id ORDER BY r.start_date DESC")?;
                let mapped = stmt.query_map([], |row| Ok(serde_json::json!({
                    "id": row.get::<_, String>(0)?, "tenant": row.get::<_, String>(1)?,
                    "monthly_rent": row.get::<_, f64>(2)?, "start_date": row.get::<_, String>(3)?,
                    "end_date": row.get::<_, Option<String>>(4)?, "security_deposit": row.get::<_, Option<f64>>(5)?,
                    "property": row.get::<_, String>(6)?,
                })))?;
                let mut v = Vec::new();
                for r in mapped { v.push(r?); }
                v
            };
            format.write_raw_json(&mut stdout, &serde_json::Value::Array(rows))?;
        }
        RealestateSubCmd::RentalDue(_args) => {
            let target = chrono::Local::now().format("%Y-%m-%d").to_string();
            let rows: Vec<serde_json::Value> = conn.prepare(
                "SELECT r.id, r.tenant_name, p.name, r.monthly_rent, r.start_date
                 FROM rentals r JOIN properties p ON p.id = r.property_id
                 WHERE r.end_date IS NULL OR r.end_date > ?1"
            )?.query_map(rusqlite::params![target], |row| Ok(serde_json::json!({
                "rental_id": row.get::<_, String>(0)?, "tenant": row.get::<_, String>(1)?,
                "property": row.get::<_, String>(2)?, "monthly_rent": row.get::<_, f64>(3)?,
                "start_date": row.get::<_, String>(4)?,
            })))?.collect::<Result<Vec<_>, _>>()?;
            format.write_raw_json(&mut stdout, &serde_json::Value::Array(rows))?;
        }
    }
    Ok(())
}
