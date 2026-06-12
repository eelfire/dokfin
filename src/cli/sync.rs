use clap::{Args, Subcommand};
use crate::core::output::OutputFormat;

#[derive(Args)]
pub struct SyncCmd {
    #[command(subcommand)]
    pub subcommand: SyncSubCmd,
}

#[derive(Subcommand)]
pub enum SyncSubCmd {
    #[command(about = "Import Zerodha tradebook CSV")]
    Zerodha(ZerodhaImportArgs),

    #[command(about = "Import EPFO passbook CSV")]
    Epfo(EpfoImportArgs),
}

#[derive(Args)]
pub struct EpfoImportArgs {
    pub file: String,
}

#[derive(Args)]
pub struct ZerodhaImportArgs {
    #[arg(long = "book")]
    pub book_id: String,

    pub file: String,
}

pub fn run(cmd: SyncSubCmd, format: &OutputFormat, conn: &rusqlite::Connection) -> anyhow::Result<()> {
    let mut stdout = std::io::stdout();

    match cmd {
        SyncSubCmd::Zerodha(args) => {
            let trades = crate::parsers::zerodha::parse_tradebook(&args.file)?;
            let mut imported = 0;
            for trade in &trades {
                let holding_id = format!(
                    "hold-{}-{}-{}",
                    trade.symbol.to_lowercase(),
                    trade.trade_date.replace('-', ""),
                    imported
                );

                let holding = crate::models::holding::Holding {
                    id: holding_id,
                    entity_id: None,
                    holding_type: "stock".to_string(),
                    symbol: Some(trade.symbol.clone()),
                    name: trade.scrip_name.clone(),
                    quantity: Some(trade.quantity),
                    avg_price: Some(trade.price),
                    buy_date: Some(trade.trade_date.clone()),
                    broker: Some("zerodha".to_string()),
                    owner_entity_id: None,
                    ownership_type: "sole".to_string(),
                    joint_owners_json: None,
                    goal_id: None,
                    created_at: None,
                };

                crate::models::holding::create(conn, &holding)?;
                imported += 1;
            }
            format.write_message(
                &mut stdout,
                &format!("Imported {imported} trades successfully"),
            )?;
        }
        SyncSubCmd::Epfo(args) => {
            let transactions = crate::parsers::epfo::parse_passbook(&args.file)?;
            let result = serde_json::json!({
                "file": args.file,
                "transactions": transactions.len(),
                "total_employee_contribution": transactions.iter()
                    .filter(|t| t.description.to_lowercase().contains("employee contribution"))
                    .map(|t| t.amount).sum::<f64>(),
                "total_employer_contribution": transactions.iter()
                    .filter(|t| t.description.to_lowercase().contains("employer contribution"))
                    .map(|t| t.amount).sum::<f64>(),
                "current_balance": transactions.last().map(|t| t.balance).unwrap_or(0.0),
            });
            format.write_raw_json(&mut stdout, &result)?;
        }
    }
    Ok(())
}
