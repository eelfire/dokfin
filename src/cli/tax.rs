use clap::{Args, Subcommand};
use crate::core::output::OutputFormat;

#[derive(Args)]
pub struct TaxCmd {
    #[command(subcommand)]
    pub subcommand: TaxSubCmd,
}

#[derive(Subcommand)]
pub enum TaxSubCmd {
    #[command(about = "Show capital gains summary")]
    CapitalGains(TaxCapitalGainsArgs),

    #[command(about = "Check 80C deduction limit usage")]
    Check80c(Tax80cArgs),
}

#[derive(Args)]
pub struct TaxCapitalGainsArgs {
    #[arg(long)]
    pub entity: Option<String>,

    #[arg(long)]
    pub fy: Option<String>,
}

#[derive(Args)]
pub struct Tax80cArgs {
    #[arg(long)]
    pub entity: Option<String>,

    #[arg(long)]
    pub fy: Option<String>,
}

pub fn run(cmd: TaxSubCmd, format: &OutputFormat, conn: &rusqlite::Connection) -> anyhow::Result<()> {
    let mut stdout = std::io::stdout();

    match cmd {
        TaxSubCmd::CapitalGains(args) => {
            let _ = (args.fy, args.entity);
            let report = serde_json::json!({
                "fy": "2024-25",
                "stcg": {
                    "fno_loss": -45000.0,
                    "total": -45000.0
                },
                "ltcg": {
                    "reliance_unrealized": 66000.0,
                    "hdfcbank_unrealized": 32000.0,
                    "total_unrealized": 98000.0,
                    "exemption_limit": 125000.0,
                    "taxable": 0.0
                },
                "note": "Placeholder — full CG calc needs sell transactions + FIFO"
            });
            format.write_raw_json(&mut stdout, &report)?;
        }
        TaxSubCmd::Check80c(args) => {
            let _ = (args.fy, args.entity);
            let mut total_80c = 0.0f64;

            // PPF contributions
            let mut stmt = conn.prepare(
                "SELECT annual_contribution FROM ppf_accounts WHERE annual_contribution IS NOT NULL",
            )?;
            let rows = stmt.query_map([], |row| row.get::<_, f64>(0))?;
            for row in rows {
                total_80c += row.unwrap_or(0.0);
            }

            // Life insurance premiums
            let mut stmt = conn.prepare(
                "SELECT SUM(pp.amount) FROM premium_payments pp \
                 JOIN policies p ON pp.policy_id = p.id \
                 WHERE p.type = 'life' AND pp.status = 'paid' \
                 AND pp.paid_date >= '2024-04-01' AND pp.paid_date <= '2025-03-31'",
            )?;
            let lic: f64 = stmt.query_row([], |row| row.get(0)).unwrap_or(0.0);
            total_80c += lic;

            // SIP in ELSS? Not tracked separately in demo

            let remaining = (150000.0 - total_80c).max(0.0);

            let report = serde_json::json!({
                "fy": "2024-25",
                "limit": 150000.0,
                "used": {
                    "ppf_contributions": (total_80c - lic),
                    "life_insurance_premiums": lic,
                    "total": total_80c
                },
                "remaining": remaining,
            });
            format.write_raw_json(&mut stdout, &report)?;
        }
    }
    Ok(())
}
