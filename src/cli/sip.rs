use clap::{Args, Subcommand};
use crate::core::output::OutputFormat;
use crate::models;

#[derive(Args)]
pub struct SipCmd {
    #[command(subcommand)]
    pub subcommand: SipSubCmd,
}

#[derive(Subcommand)]
pub enum SipSubCmd {
    #[command(about = "Create a new SIP")]
    Create(SipCreateArgs),

    #[command(about = "List SIPs")]
    List(SipListArgs),

    #[command(about = "Get SIP details")]
    Get(SipGetArgs),

    #[command(about = "Delete a SIP")]
    Delete(SipDeleteArgs),

    #[command(about = "Show upcoming SIP calendar")]
    Calendar(SipCalendarArgs),

    #[command(about = "Record a SIP installment")]
    Record(SipRecordArgs),

    #[command(about = "Set NAV for a fund")]
    Nav(NavArgs),
}

#[derive(Args)]
pub struct SipCreateArgs {
    #[arg(long)]
    pub id: String,

    #[arg(long = "holding")]
    pub holding_id: String,

    #[arg(long)]
    pub amount: f64,

    #[arg(long)]
    pub frequency: String,

    #[arg(long = "sip-date")]
    pub sip_date: i64,

    #[arg(long)]
    pub start_date: String,

    #[arg(long = "end-date")]
    pub end_date: Option<String>,
}

#[derive(Args)]
pub struct SipListArgs {
    #[arg(long)]
    pub status: Option<String>,
}

#[derive(Args)]
pub struct SipGetArgs {
    pub id: String,
}

#[derive(Args)]
pub struct SipDeleteArgs {
    pub id: String,
}

#[derive(Args)]
pub struct SipCalendarArgs {
    #[arg(long, default_value = "2026-06")]
    pub month: String,
}

#[derive(Args)]
pub struct SipRecordArgs {
    #[arg(long = "sip")]
    pub sip_id: String,

    #[arg(long)]
    pub date: Option<String>,

    #[arg(long)]
    pub nav: Option<f64>,
}

#[derive(Args)]
pub struct NavArgs {
    #[arg(long = "holding")]
    pub holding_id: String,

    #[arg(long)]
    pub date: String,

    #[arg(long)]
    pub nav: f64,
}

pub fn run(cmd: SipSubCmd, format: &OutputFormat, conn: &rusqlite::Connection) -> anyhow::Result<()> {
    let mut stdout = std::io::stdout();
    use rusqlite::params;

    match cmd {
        SipSubCmd::Create(args) => {
            let sip = models::sip::SipConfig {
                id: args.id,
                holding_id: args.holding_id,
                amount: args.amount,
                frequency: args.frequency,
                sip_date: args.sip_date,
                start_date: args.start_date,
                end_date: args.end_date,
                status: "active".to_string(),
                created_at: None,
            };
            models::sip::create(conn, &sip)?;
            format.write_message(&mut stdout, "SIP created")?;
        }
        SipSubCmd::List(args) => {
            let sips = if let Some(s) = args.status {
                models::sip::list_by_status(conn, &s)?
            } else {
                models::sip::list_all(conn)?
            };
            format.write(&mut stdout, &sips, None)?;
        }
        SipSubCmd::Get(args) => {
            let sip = models::sip::get(conn, &args.id)?;
            format.write_single(&mut stdout, &sip)?;
        }
        SipSubCmd::Delete(args) => {
            models::sip::delete(conn, &args.id)?;
            format.write_message(&mut stdout, &format!("SIP {} deleted", args.id))?;
        }
        SipSubCmd::Calendar(args) => {
            let parts: Vec<&str> = args.month.split('-').collect();
            let year: i32 = parts[0].parse()?;
            let month: u32 = parts[1].parse()?;
            let calendar = models::sip::get_calendar(conn, year, month)?;
            format.write_raw_json(&mut stdout, &serde_json::to_value(&calendar)?)?;
        }
        SipSubCmd::Record(args) => {
            let date = args.date.unwrap_or_else(|| chrono::Local::now().format("%Y-%m-%d").to_string());
            let result = models::sip::record_sip(conn, &args.sip_id, &date, args.nav)?;
            format.write_raw_json(&mut stdout, &result)?;
        }
        SipSubCmd::Nav(args) => {
            conn.execute(
                "INSERT OR REPLACE INTO nav_history (holding_id, date, nav) VALUES (?1, ?2, ?3)",
                params![args.holding_id, args.date, args.nav],
            )?;
            format.write_message(&mut stdout, "NAV recorded")?;
        }
    }
    Ok(())
}
