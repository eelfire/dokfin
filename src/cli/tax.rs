use clap::{Args, Subcommand};
use crate::core::output::OutputFormat;
use crate::models;

#[derive(Args)]
pub struct TaxCmd {
    #[command(subcommand)]
    pub subcommand: TaxSubCmd,
}

#[derive(Subcommand)]
pub enum TaxSubCmd {
    #[command(about = "Capital gains summary with FIFO calculation")]
    CapitalGains(CapitalGainsArgs),

    #[command(about = "ITR estimation (old vs new regime)")]
    Itr(ItrCmd),

    #[command(about = "Check 80C deduction usage")]
    Check80c(Check80cArgs),

    #[command(about = "Check 80D health insurance deduction")]
    Check80d(Check80dArgs),

    #[command(about = "List TDS deductions by section")]
    Tds(TdsArgs),
}

#[derive(Args)]
pub struct CapitalGainsArgs {
    #[arg(long, default_value = "2024-25")]
    pub fy: String,
}

#[derive(Args)]
pub struct ItrCmd {
    #[command(subcommand)]
    pub subcommand: ItrSubCmd,
}

#[derive(Subcommand)]
pub enum ItrSubCmd {
    #[command(about = "Estimate tax under old and new regime")]
    Estimate(ItrEstimateArgs),
}

#[derive(Args)]
pub struct ItrEstimateArgs {
    #[arg(long, default_value = "2024-25")]
    pub fy: String,
}

#[derive(Args)]
pub struct Check80cArgs {
    #[arg(long, default_value = "2024-25")]
    pub fy: String,
}

#[derive(Args)]
pub struct Check80dArgs {
    #[arg(long, default_value = "2024-25")]
    pub fy: String,
}

#[derive(Args)]
pub struct TdsArgs {
    #[arg(long, default_value = "2024-25")]
    pub fy: String,
}

pub fn run(cmd: TaxSubCmd, format: &OutputFormat, conn: &rusqlite::Connection) -> anyhow::Result<()> {
    let mut stdout = std::io::stdout();

    match cmd {
        TaxSubCmd::CapitalGains(args) => {
            let (fy_start, fy_end) = models::tax::parse_fy(&args.fy)?;
            let summary = models::tax::compute_capital_gains(conn, &fy_start, &fy_end, None)?;
            format.write_raw_json(&mut stdout, &serde_json::to_value(&summary)?)?;
        }
        TaxSubCmd::Itr(itr_cmd) => match itr_cmd.subcommand {
            ItrSubCmd::Estimate(args) => {
                let (fy_start, fy_end) = models::tax::parse_fy(&args.fy)?;
                let estimate = models::tax::compute_itr(conn, &args.fy, &fy_start, &fy_end, None)?;
                format.write_raw_json(&mut stdout, &serde_json::to_value(&estimate)?)?;
            }
        },
        TaxSubCmd::Check80c(args) => {
            let (fy_start, fy_end) = models::tax::parse_fy(&args.fy)?;
            let deductions = models::tax::compute_80c(conn, &fy_start, &fy_end)?;
            let total: f64 = deductions.iter().map(|d| d.amount).sum();
            let limit = 150000.0;
            let result = serde_json::json!({
                "fy": args.fy,
                "deductions": deductions,
                "used": { "total": total.min(limit) },
                "remaining": (limit - total).max(0.0),
                "limit": limit,
            });
            format.write_raw_json(&mut stdout, &result)?;
        }
        TaxSubCmd::Check80d(args) => {
            let (fy_start, fy_end) = models::tax::parse_fy(&args.fy)?;
            let total = models::tax::compute_80d(conn, &fy_start, &fy_end)?;
            let result = serde_json::json!({
                "fy": args.fy,
                "deduction_80d": total,
            });
            format.write_raw_json(&mut stdout, &result)?;
        }
        TaxSubCmd::Tds(args) => {
            let (fy_start, fy_end) = models::tax::parse_fy(&args.fy)?;
            let tds_list = models::tax::compute_tds(conn, &fy_start, &fy_end)?;
            let result = serde_json::json!({ "tds_entries": tds_list });
            format.write_raw_json(&mut stdout, &result)?;
        }
    }
    Ok(())
}
