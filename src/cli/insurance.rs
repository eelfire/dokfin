use clap::{Args, Subcommand};
use crate::core::output::OutputFormat;

#[derive(Args)]
pub struct InsuranceCmd {
    #[command(subcommand)]
    pub subcommand: InsuranceSubCmd,
}

#[derive(Subcommand)]
pub enum InsuranceSubCmd {
    #[command(about = "List insurance policies")]
    Policy(PolicyCmd),

    #[command(about = "Show upcoming premium payments")]
    Premium(PremiumArgs),

    #[command(about = "Manage insurance claims")]
    Claim(ClaimCmd),
}

#[derive(Args)]
pub struct PolicyCmd {
    #[command(subcommand)]
    pub subcommand: PolicySubCmd,
}

#[derive(Subcommand)]
pub enum PolicySubCmd {
    #[command(about = "List all policies")]
    List(PolicyListArgs),

    #[command(about = "Get policy details")]
    Get(PolicyGetArgs),
}

#[derive(Args, Default)]
pub struct PolicyListArgs {
    #[arg(long)]
    pub entity: Option<String>,
}

#[derive(Args)]
pub struct PolicyGetArgs {
    pub id: String,
}

#[derive(Args)]
pub struct PremiumArgs {
    #[arg(long, default_value = "3")]
    pub months: i64,
}

#[derive(Args)]
pub struct ClaimCmd {
    #[command(subcommand)]
    pub subcommand: ClaimSubCmd,
}

#[derive(Subcommand)]
pub enum ClaimSubCmd {
    #[command(about = "File a new insurance claim")]
    File(ClaimFileArgs),

    #[command(about = "List claims")]
    List(ClaimListArgs),

    #[command(about = "Update claim status")]
    Update(ClaimUpdateArgs),
}

#[derive(Args)]
pub struct ClaimFileArgs {
    #[arg(long)]
    pub id: String,

    #[arg(long)]
    pub policy_id: String,

    #[arg(long)]
    pub claim_type: String,

    #[arg(long)]
    pub hospital: Option<String>,

    #[arg(long)]
    pub admission_date: Option<String>,

    #[arg(long)]
    pub discharge_date: Option<String>,

    #[arg(long)]
    pub total_bill: f64,

    #[arg(long)]
    pub claimed_amount: f64,
}

#[derive(Args, Default)]
pub struct ClaimListArgs {
    #[arg(long)]
    pub policy_id: Option<String>,
}

#[derive(Args)]
pub struct ClaimUpdateArgs {
    pub id: String,

    #[arg(long)]
    pub status: String,

    #[arg(long)]
    pub approved_amount: Option<f64>,

    #[arg(long, default_value = "0")]
    pub cashless_amount: f64,

    #[arg(long, default_value = "0")]
    pub out_of_pocket: f64,

    #[arg(long)]
    pub settled_date: Option<String>,
}

pub fn run(cmd: InsuranceSubCmd, format: &OutputFormat, conn: &rusqlite::Connection) -> anyhow::Result<()> {
    let mut stdout = std::io::stdout();

    match cmd {
        InsuranceSubCmd::Policy(p) => run_policy(p.subcommand, format, conn),
        InsuranceSubCmd::Premium(args) => {
            let due = crate::models::policy::premium_due(conn, args.months)?;
            format.write_raw_json(&mut stdout, &serde_json::Value::Array(due))?;
            Ok(())
        }
        InsuranceSubCmd::Claim(c) => run_claim(c.subcommand, format, conn),
    }
}

fn run_policy(cmd: PolicySubCmd, format: &OutputFormat, conn: &rusqlite::Connection) -> anyhow::Result<()> {
    let mut stdout = std::io::stdout();
    match cmd {
        PolicySubCmd::List(args) => {
            let policies = if let Some(entity) = args.entity {
                crate::models::policy::list_by_entity(conn, &entity)?
            } else {
                crate::models::policy::list_all(conn)?
            };
            format.write(&mut stdout, &policies, None)?;
        }
        PolicySubCmd::Get(args) => {
            let policies = crate::models::policy::list_all(conn)?;
            let policy = policies.iter().find(|p| p.id == args.id)
                .ok_or_else(|| anyhow::anyhow!("Policy '{}' not found", args.id))?;
            format.write_single(&mut stdout, policy)?;
        }
    }
    Ok(())
}

fn run_claim(cmd: ClaimSubCmd, format: &OutputFormat, conn: &rusqlite::Connection) -> anyhow::Result<()> {
    let mut stdout = std::io::stdout();
    use rusqlite::params;

    match cmd {
        ClaimSubCmd::File(args) => {
            conn.execute(
                "INSERT INTO insurance_claims (id, policy_id, claim_type, hospital_name, admission_date, \
                 discharge_date, total_bill, claimed_amount, approved_amount, cashless_amount, \
                 reimbursement_amount, out_of_pocket, status, filed_date) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 0, 0, 0, 0, 'filed', date('now'))",
                params![args.id, args.policy_id, args.claim_type, args.hospital, args.admission_date, args.discharge_date, args.total_bill, args.claimed_amount],
            )?;
            format.write_message(&mut stdout, "Claim filed successfully")?;
        }
        ClaimSubCmd::List(args) => {
            let mut sql = String::from(
                "SELECT ic.id, ic.policy_id, ic.claim_type, ic.hospital_name, ic.admission_date, \
                 ic.total_bill, ic.claimed_amount, ic.approved_amount, ic.status, ic.filed_date \
                 FROM insurance_claims ic WHERE 1=1"
            );
            let mut param_values: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();
            if let Some(ref pid) = args.policy_id {
                sql.push_str(&format!(" AND ic.policy_id = ?{}", param_values.len() + 1));
                param_values.push(Box::new(pid.clone()));
            }
            sql.push_str(" ORDER BY ic.filed_date DESC");

            let mut stmt = conn.prepare(&sql)?;
            let params_refs: Vec<&dyn rusqlite::types::ToSql> = param_values.iter().map(|p| p.as_ref()).collect();
            let rows = stmt.query_map(rusqlite::params_from_iter(params_refs), |row| {
                Ok(serde_json::json!({
                    "id": row.get::<_, String>(0)?,
                    "policy_id": row.get::<_, String>(1)?,
                    "claim_type": row.get::<_, String>(2)?,
                    "hospital": row.get::<_, Option<String>>(3)?,
                    "admission_date": row.get::<_, Option<String>>(4)?,
                    "total_bill": row.get::<_, f64>(5)?,
                    "claimed_amount": row.get::<_, f64>(6)?,
                    "approved_amount": row.get::<_, f64>(7)?,
                    "status": row.get::<_, String>(8)?,
                    "filed_date": row.get::<_, Option<String>>(9)?,
                }))
            })?;

            let results: Vec<serde_json::Value> = rows.collect::<Result<Vec<_>, _>>()?;
            format.write_raw_json(&mut stdout, &serde_json::Value::Array(results))?;
        }
        ClaimSubCmd::Update(args) => {
            conn.execute(
                "UPDATE insurance_claims SET status = ?1, approved_amount = ?2, \
                 cashless_amount = ?3, out_of_pocket = ?4, settled_date = ?5, \
                 reimbursement_amount = ?2 - ?3 - ?4 \
                 WHERE id = ?6",
                params![args.status, args.approved_amount.unwrap_or(0.0), args.cashless_amount, args.out_of_pocket, args.settled_date, args.id],
            )?;
            format.write_message(&mut stdout, "Claim updated")?;
        }
    }
    Ok(())
}
