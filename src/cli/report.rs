use clap::{Args, Subcommand};
use crate::core::output::OutputFormat;
use crate::reports;

#[derive(Args)]
pub struct ReportCmd {
    #[command(subcommand)]
    pub subcommand: ReportSubCmd,
}

#[derive(Subcommand)]
pub enum ReportSubCmd {
    #[command(about = "Net worth report")]
    Networth(ReportNetworthArgs),

    #[command(about = "Aggregate net worth across multiple books")]
    Aggregate(ReportAggregateArgs),

    #[command(about = "Asset allocation report")]
    Allocation(ReportAllocationArgs),

    #[command(about = "Financial summary")]
    Summary(ReportSummaryArgs),
}

#[derive(Args)]
pub struct ReportNetworthArgs {
    #[arg(long = "book")]
    pub book_id: Option<String>,

    #[arg(long)]
    pub date: Option<String>,

    #[arg(long)]
    pub entity: Option<String>,
}

#[derive(Args)]
pub struct ReportAggregateArgs {
    #[arg(long = "books", value_delimiter = ',')]
    pub book_ids: Vec<String>,
}

#[derive(Args, Default)]
pub struct ReportAllocationArgs {}

#[derive(Args)]
pub struct ReportSummaryArgs {
    #[arg(long)]
    pub fy: Option<String>,
}

pub fn run(cmd: ReportSubCmd, format: &OutputFormat, conn: &rusqlite::Connection) -> anyhow::Result<()> {
    let mut stdout = std::io::stdout();

    match cmd {
        ReportSubCmd::Networth(args) => {
            let networth = reports::networth::calculate(conn, args.book_id.as_deref(), args.date.as_deref())?;
            format.write_raw_json(&mut stdout, &networth)?;
        }
        ReportSubCmd::Aggregate(args) => {
            let mut all_assets = 0.0;
            let mut all_liabilities = 0.0;
            let mut book_results = serde_json::Map::new();

            for book_id in &args.book_ids {
                let nw = reports::networth::calculate(conn, Some(book_id), None)?;
                all_assets += nw["total_assets"].as_f64().unwrap_or(0.0);
                all_liabilities += nw["total_liabilities"].as_f64().unwrap_or(0.0).abs();
                book_results.insert(book_id.clone(), nw);
            }

            let result = serde_json::json!({
                "net_worth": all_assets - all_liabilities,
                "total_assets": all_assets,
                "total_liabilities": all_liabilities,
                "books": book_results,
            });
            format.write_raw_json(&mut stdout, &result)?;
        }
        ReportSubCmd::Allocation(_) => {
            let nw = reports::networth::calculate(conn, None, None)?;
            let gold = nw["assets"]["gold"]["total"].as_f64().unwrap_or(0.0);
            let props = nw["assets"]["properties"].as_array()
                .map(|a| a.iter().filter_map(|v| v["value"].as_f64()).sum::<f64>())
                .unwrap_or(0.0);
            let fds = nw["assets"]["fixed_deposits"].as_array()
                .map(|a| a.iter().filter_map(|v| v["value"].as_f64()).sum::<f64>())
                .unwrap_or(0.0);
            let ppfs = nw["assets"]["ppf_accounts"].as_array()
                .map(|a| a.iter().filter_map(|v| v["value"].as_f64()).sum::<f64>())
                .unwrap_or(0.0);
            let banks = nw["assets"]["bank_balances"].as_array()
                .map(|a| a.iter().filter_map(|v| v["balance"].as_f64()).filter(|&b| b > 0.0).sum::<f64>())
                .unwrap_or(0.0);
            let stocks_val = nw["assets"]["stocks"].as_array()
                .map(|a| a.iter().filter_map(|v| v["value"].as_f64()).sum::<f64>())
                .unwrap_or(0.0);
            let mf_val = nw["assets"]["mutual_funds"].as_array()
                .map(|a| a.iter().filter_map(|v| v["value"].as_f64()).sum::<f64>())
                .unwrap_or(0.0);

            let total = gold + props + fds + ppfs + banks + stocks_val + mf_val;
            let pct = |v: f64| if total > 0.0 { ((v / total) * 1000.0).round() / 10.0 } else { 0.0 };

            let result = serde_json::json!({
                "total": total,
                "allocation": {
                    "gold": { "value": gold, "percent": pct(gold) },
                    "real_estate": { "value": props, "percent": pct(props) },
                    "fixed_deposits": { "value": fds, "percent": pct(fds) },
                    "ppf": { "value": ppfs, "percent": pct(ppfs) },
                    "cash_and_bank": { "value": banks, "percent": pct(banks) },
                    "stocks": { "value": stocks_val, "percent": pct(stocks_val) },
                    "mutual_funds": { "value": mf_val, "percent": pct(mf_val) }
                }
            });
            format.write_raw_json(&mut stdout, &result)?;
        }
        ReportSubCmd::Summary(_) => {
            let nw = reports::networth::calculate(conn, None, None)?;
            let net_worth = nw["net_worth"].as_f64().unwrap_or(0.0);
            let total_assets = nw["total_assets"].as_f64().unwrap_or(0.0);
            let total_liabilities = nw["total_liabilities"].as_f64().unwrap_or(0.0).abs();

            // Count items
            let entity_count: i64 = conn.query_row(
                "SELECT COUNT(*) FROM entities WHERE status = 'active'", [], |r| r.get(0)
            ).unwrap_or(0);
            let policy_count: i64 = conn.query_row(
                "SELECT COUNT(*) FROM policies WHERE status = 'active'", [], |r| r.get(0)
            ).unwrap_or(0);
            let doc_count: i64 = conn.query_row(
                "SELECT COUNT(*) FROM documents", [], |r| r.get(0)
            ).unwrap_or(0);
            let loan_count: i64 = conn.query_row(
                "SELECT COUNT(*) FROM loans WHERE status = 'active'", [], |r| r.get(0)
            ).unwrap_or(0);

            // Upcoming premiums
            let pending_premiums: f64 = conn.query_row(
                "SELECT COALESCE(SUM(amount),0) FROM premium_payments WHERE status='pending'", [], |r| r.get(0)
            ).unwrap_or(0.0);

            let result = serde_json::json!({
                "net_worth": net_worth,
                "total_assets": total_assets,
                "total_liabilities": total_liabilities,
                "debt_to_asset_ratio": if total_assets > 0.0 { ((total_liabilities / total_assets) * 100.0).round() / 100.0 } else { 0.0 },
                "counts": {
                    "entities": entity_count,
                    "insurance_policies": policy_count,
                    "documents": doc_count,
                    "active_loans": loan_count
                },
                "pending_premiums": pending_premiums,
                "generated_at": chrono::Utc::now().to_rfc3339(),
            });
            format.write_raw_json(&mut stdout, &result)?;
        }
    }
    Ok(())
}
