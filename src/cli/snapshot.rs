use clap::{Args, Subcommand};
use crate::core::output::OutputFormat;
use crate::models;

#[derive(Args)]
pub struct SnapshotCmd {
    #[command(subcommand)]
    pub subcommand: SnapshotSubCmd,
}

#[derive(Subcommand)]
pub enum SnapshotSubCmd {
    #[command(about = "Take a net worth snapshot")]
    Take(SnapshotTakeArgs),

    #[command(about = "List snapshots")]
    List(SnapshotListArgs),

    #[command(about = "Get snapshot details")]
    Get(SnapshotGetArgs),

    #[command(about = "Show snapshot history with growth percentages")]
    History(SnapshotHistoryArgs),

    #[command(about = "Compare two snapshots side-by-side")]
    Delta(SnapshotDeltaArgs),

    #[command(about = "Delete a snapshot")]
    Delete(SnapshotDeleteArgs),
}

#[derive(Args)]
pub struct SnapshotTakeArgs {
    #[arg(long)]
    pub label: Option<String>,
}

#[derive(Args)]
pub struct SnapshotListArgs {
    #[arg(long, default_value = "50")]
    pub limit: i64,
}

#[derive(Args)]
pub struct SnapshotGetArgs {
    pub id: i64,
}

#[derive(Args)]
pub struct SnapshotHistoryArgs {
    #[arg(long, default_value = "12")]
    pub limit: i64,
}

#[derive(Args)]
pub struct SnapshotDeltaArgs {
    pub id1: i64,
    pub id2: i64,
}

#[derive(Args)]
pub struct SnapshotDeleteArgs {
    pub id: i64,
}

pub fn run(cmd: SnapshotSubCmd, format: &OutputFormat, conn: &rusqlite::Connection) -> anyhow::Result<()> {
    let mut stdout = std::io::stdout();

    match cmd {
        SnapshotSubCmd::Take(args) => {
            let report = crate::reports::networth::calculate(conn, None, None)?;
            let total_assets = report["total_assets"].as_f64().unwrap_or(0.0);
            let total_liabilities = report["total_liabilities"].as_f64().unwrap_or(0.0);
            let net_worth = report["net_worth"].as_f64().unwrap_or(0.0);
            let breakdown = serde_json::to_string(&report)?;

            let id = models::snapshot::create(
                conn,
                args.label.as_deref(),
                total_assets,
                total_liabilities,
                net_worth,
                &breakdown,
            )?;

            let snapshot = models::snapshot::get(conn, id)?;
            let out = serde_json::json!({
                "id": snapshot.id,
                "taken_at": snapshot.taken_at,
                "label": snapshot.label,
                "total_assets": snapshot.total_assets,
                "total_liabilities": snapshot.total_liabilities,
                "net_worth": snapshot.net_worth,
                "breakdown": serde_json::from_str::<serde_json::Value>(&snapshot.breakdown).unwrap_or_default(),
            });
            format.write_raw_json(&mut stdout, &out)?;
        }
        SnapshotSubCmd::List(args) => {
            let snapshots = models::snapshot::list_all(conn, Some(args.limit))?;
            format.write(&mut stdout, &snapshots, None)?;
        }
        SnapshotSubCmd::Get(args) => {
            let snapshot = models::snapshot::get(conn, args.id)?;
            let out = serde_json::json!({
                "id": snapshot.id,
                "taken_at": snapshot.taken_at,
                "label": snapshot.label,
                "total_assets": snapshot.total_assets,
                "total_liabilities": snapshot.total_liabilities,
                "net_worth": snapshot.net_worth,
                "breakdown": serde_json::from_str::<serde_json::Value>(&snapshot.breakdown).unwrap_or_default(),
            });
            format.write_raw_json(&mut stdout, &out)?;
        }
        SnapshotSubCmd::History(args) => {
            let snapshots = models::snapshot::list_all(conn, Some(args.limit))?;
            let mut result: Vec<serde_json::Value> = Vec::new();

            for (i, s) in snapshots.iter().enumerate() {
                let mut item = serde_json::json!({
                    "id": s.id,
                    "taken_at": s.taken_at,
                    "label": s.label,
                    "total_assets": s.total_assets,
                    "total_liabilities": s.total_liabilities,
                    "net_worth": s.net_worth,
                    "growth_pct": null,
                });

                if i + 1 < snapshots.len() {
                    let prev = &snapshots[i + 1];
                    if prev.net_worth != 0.0 {
                        let pct = ((s.net_worth - prev.net_worth) / prev.net_worth.abs()) * 100.0;
                        item["growth_pct"] = serde_json::json!((pct * 100.0).round() / 100.0);
                    } else if s.net_worth != 0.0 {
                        item["growth_pct"] = serde_json::Value::Null;
                    } else {
                        item["growth_pct"] = serde_json::json!(0.0);
                    }
                }
                result.push(item);
            }

            format.write_raw_json(&mut stdout, &serde_json::Value::Array(result))?;
        }
        SnapshotSubCmd::Delta(args) => {
            let s1 = models::snapshot::get(conn, args.id1)?;
            let s2 = models::snapshot::get(conn, args.id2)?;

            let b1: serde_json::Value = serde_json::from_str(&s1.breakdown)?;
            let b2: serde_json::Value = serde_json::from_str(&s2.breakdown)?;

            let cat = |b: &serde_json::Value, path: &[&str]| -> f64 {
                let mut v = b;
                for p in path {
                    v = match v.get(*p) { Some(x) => x, None => return 0.0 };
                }
                v.as_f64().unwrap_or(0.0)
            };

            let diff = |v1: f64, v2: f64| -> serde_json::Value {
                let change = v2 - v1;
                let pct = if v1 != 0.0 { (change / v1.abs()) * 100.0 } else if v2 != 0.0 { f64::NAN } else { 0.0 };
                serde_json::json!({
                    "from": v1,
                    "to": v2,
                    "change": change,
                    "change_pct": if pct.is_nan() { serde_json::Value::Null } else { serde_json::json!((pct * 100.0).round() / 100.0) }
                })
            };

            let result = serde_json::json!({
                "snapshot_1": { "id": s1.id, "taken_at": s1.taken_at, "label": s1.label },
                "snapshot_2": { "id": s2.id, "taken_at": s2.taken_at, "label": s2.label },
                "deltas": {
                    "total_assets": diff(s1.total_assets, s2.total_assets),
                    "total_liabilities": diff(s1.total_liabilities, s2.total_liabilities),
                    "net_worth": diff(s1.net_worth, s2.net_worth),
                    "gold": diff(cat(&b1, &["assets", "gold", "total"]), cat(&b2, &["assets", "gold", "total"])),
                    "properties": diff(
                        b1["assets"]["properties"].as_array().map_or(0.0, |a| a.iter().filter_map(|x| x["value"].as_f64()).sum()),
                        b2["assets"]["properties"].as_array().map_or(0.0, |a| a.iter().filter_map(|x| x["value"].as_f64()).sum()),
                    ),
                    "fixed_deposits": diff(
                        b1["assets"]["fixed_deposits"].as_array().map_or(0.0, |a| a.iter().filter_map(|x| x["value"].as_f64()).sum()),
                        b2["assets"]["fixed_deposits"].as_array().map_or(0.0, |a| a.iter().filter_map(|x| x["value"].as_f64()).sum()),
                    ),
                    "stocks": diff(
                        b1["assets"]["stocks"].as_array().map_or(0.0, |a| a.iter().filter_map(|x| x["value"].as_f64()).sum()),
                        b2["assets"]["stocks"].as_array().map_or(0.0, |a| a.iter().filter_map(|x| x["value"].as_f64()).sum()),
                    ),
                    "mutual_funds": diff(
                        b1["assets"]["mutual_funds"].as_array().map_or(0.0, |a| a.iter().filter_map(|x| x["value"].as_f64()).sum()),
                        b2["assets"]["mutual_funds"].as_array().map_or(0.0, |a| a.iter().filter_map(|x| x["value"].as_f64()).sum()),
                    ),
                    "ppf_accounts": diff(
                        b1["assets"]["ppf_accounts"].as_array().map_or(0.0, |a| a.iter().filter_map(|x| x["value"].as_f64()).sum()),
                        b2["assets"]["ppf_accounts"].as_array().map_or(0.0, |a| a.iter().filter_map(|x| x["value"].as_f64()).sum()),
                    ),
                    "journal_liabilities": diff(
                        b1["liabilities"].as_array().map_or(0.0, |a| a.iter().filter_map(|x| x["balance"].as_f64()).sum()),
                        b2["liabilities"].as_array().map_or(0.0, |a| a.iter().filter_map(|x| x["balance"].as_f64()).sum()),
                    ),
                    "loans": diff(
                        b1["loans"].as_array().map_or(0.0, |a| a.iter().filter_map(|x| x["balance"].as_f64()).sum()),
                        b2["loans"].as_array().map_or(0.0, |a| a.iter().filter_map(|x| x["balance"].as_f64()).sum()),
                    ),
                }
            });

            format.write_raw_json(&mut stdout, &result)?;
        }
        SnapshotSubCmd::Delete(args) => {
            models::snapshot::delete(conn, args.id)?;
            format.write_message(&mut stdout, &format!("Snapshot {} deleted", args.id))?;
        }
    }
    Ok(())
}
