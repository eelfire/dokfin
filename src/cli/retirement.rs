use clap::{Args, Subcommand};
use crate::core::output::OutputFormat;
use crate::models;

#[derive(Args)]
pub struct RetirementCmd {
    #[command(subcommand)]
    pub subcommand: RetirementSubCmd,
}

#[derive(Subcommand)]
pub enum RetirementSubCmd {
    #[command(about = "Calculate retirement corpus needed")]
    Corpus(CorpusArgs),

    #[command(about = "Simulate withdrawal phase")]
    Withdraw(WithdrawArgs),

    #[command(about = "Calculate retirement readiness score")]
    Score(ScoreArgs),

    #[command(about = "Manage retirement plans")]
    Plan(PlanCmd),
}

#[derive(Args)]
pub struct CorpusArgs {
    #[arg(long)]
    pub monthly_expense: f64,

    #[arg(long)]
    pub current_age: i64,

    #[arg(long)]
    pub retire_age: i64,

    #[arg(long, default_value = "85")]
    pub life_expectancy: i64,

    #[arg(long, default_value = "6.0")]
    pub inflation: f64,

    #[arg(long, default_value = "8.0")]
    pub expected_return: f64,

    #[arg(long, default_value = "25")]
    pub safety_margin_pct: f64,
}

#[derive(Args)]
pub struct WithdrawArgs {
    #[arg(long)]
    pub corpus: f64,

    #[arg(long)]
    pub rate: f64,

    #[arg(long, default_value = "30")]
    pub years: i64,
}

#[derive(Args)]
pub struct ScoreArgs {
    #[arg(long)]
    pub monthly_expense: Option<f64>,

    #[arg(long, default_value = "40")]
    pub current_age: i64,

    #[arg(long, default_value = "60")]
    pub retire_age: i64,

    #[arg(long, default_value = "85")]
    pub life_expectancy: i64,

    #[arg(long, default_value = "6.0")]
    pub inflation: f64,
}

#[derive(Args)]
pub struct PlanCmd {
    #[command(subcommand)]
    pub subcommand: PlanSubCmd,
}

#[derive(Subcommand)]
pub enum PlanSubCmd {
    #[command(about = "Create a retirement plan")]
    Create(PlanCreateArgs),

    #[command(about = "List retirement plans")]
    List(PlanListArgs),

    #[command(about = "Get retirement plan details")]
    Get(PlanGetArgs),

    #[command(about = "Delete a retirement plan")]
    Delete(PlanDeleteArgs),
}

#[derive(Args)]
pub struct PlanCreateArgs {
    #[arg(long)]
    pub id: String,

    #[arg(long)]
    pub entity_id: Option<String>,

    #[arg(long)]
    pub monthly_expense: f64,

    #[arg(long)]
    pub current_age: i64,

    #[arg(long)]
    pub retire_age: i64,

    #[arg(long, default_value = "85")]
    pub life_expectancy: i64,

    #[arg(long, default_value = "6.0")]
    pub inflation: f64,

    #[arg(long, default_value = "8.0")]
    pub expected_return: f64,
}

#[derive(Args)]
pub struct PlanListArgs {
    #[arg(long)]
    pub entity_id: Option<String>,
}

#[derive(Args)]
pub struct PlanGetArgs {
    pub id: String,
}

#[derive(Args)]
pub struct PlanDeleteArgs {
    pub id: String,
}

pub fn run(cmd: RetirementSubCmd, format: &OutputFormat, conn: &rusqlite::Connection) -> anyhow::Result<()> {
    let mut stdout = std::io::stdout();

    match cmd {
        RetirementSubCmd::Corpus(args) => {
            let years_to_retirement = (args.retire_age - args.current_age).max(1) as f64;
            let years_in_retirement = (args.life_expectancy - args.retire_age).max(1) as f64;

            let inflation_factor = (1.0 + args.inflation / 100.0).powf(years_to_retirement);
            let inflated_monthly = args.monthly_expense * inflation_factor;
            let base_corpus = inflated_monthly * 12.0 * years_in_retirement;
            let safety_multiplier = 1.0 + args.safety_margin_pct / 100.0;
            let corpus_needed = base_corpus * safety_multiplier;

            let result = serde_json::json!({
                "monthly_expense_now": args.monthly_expense,
                "monthly_expense_at_retirement": (inflated_monthly * 100.0).round() / 100.0,
                "years_to_retirement": args.retire_age - args.current_age,
                "years_in_retirement": args.life_expectancy - args.retire_age,
                "inflation": args.inflation,
                "safety_margin_pct": args.safety_margin_pct,
                "corpus_needed": (corpus_needed * 100.0).round() / 100.0,
                "current_age": args.current_age,
                "retire_age": args.retire_age,
            });
            format.write_raw_json(&mut stdout, &result)?;
        }
        RetirementSubCmd::Withdraw(args) => {
            let withdrawal_rate = args.rate / 100.0;
            let annual_withdrawal = args.corpus * withdrawal_rate;
            let mut schedule = Vec::new();
            let mut balance = args.corpus;

            for year in 1..=args.years {
                let withdrawal = annual_withdrawal.min(balance);
                balance -= withdrawal;
                schedule.push(serde_json::json!({
                    "year": year,
                    "opening_balance": (balance + withdrawal),
                    "withdrawal": withdrawal,
                    "closing_balance": balance,
                    "exhausted": balance <= 0.0,
                }));
                if balance <= 0.0 { break; }
            }

            let result = serde_json::json!({
                "corpus": args.corpus,
                "withdrawal_rate_pct": args.rate,
                "annual_withdrawal": annual_withdrawal,
                "projected_years": args.years,
                "years_until_exhaustion": schedule.iter().filter(|s| !s["exhausted"].as_bool().unwrap_or(true)).count(),
                "schedule": schedule,
            });
            format.write_raw_json(&mut stdout, &result)?;
        }
        RetirementSubCmd::Score(args) => {
            let monthly_expense = args.monthly_expense.unwrap_or(50000.0);
            let years_to_retirement = (args.retire_age - args.current_age).max(1) as f64;
            let years_in_retirement = (args.life_expectancy - args.retire_age).max(1) as f64;

            let inflation_factor = (1.0 + args.inflation / 100.0).powf(years_to_retirement);
            let inflated_monthly = monthly_expense * inflation_factor;
            let corpus_needed = inflated_monthly * 12.0 * years_in_retirement * 1.25;

            let mut current_retirement_assets = 0.0f64;

            if let Ok(ppf_accounts) = crate::models::ppf::list_all(conn) {
                current_retirement_assets += ppf_accounts.iter().map(|p| p.current_balance).sum::<f64>();
            }

            let _ = current_retirement_assets;

            let readiness_pct = if corpus_needed > 0.0 {
                ((current_retirement_assets / corpus_needed) * 100.0).min(100.0)
            } else { 0.0 };

            let result = serde_json::json!({
                "corpus_needed": (corpus_needed * 100.0).round() / 100.0,
                "current_retirement_assets": current_retirement_assets,
                "shortfall": ((corpus_needed - current_retirement_assets) * 100.0).round() / 100.0,
                "readiness_pct": (readiness_pct * 100.0).round() / 100.0,
                "monthly_expense": monthly_expense,
            });
            format.write_raw_json(&mut stdout, &result)?;
        }
        RetirementSubCmd::Plan(plan_cmd) => {
            match plan_cmd.subcommand {
                PlanSubCmd::Create(args) => {
                    let plan = models::retirement::RetirementPlan {
                        id: args.id,
                        entity_id: args.entity_id,
                        monthly_expense: args.monthly_expense,
                        current_age: args.current_age,
                        retire_age: args.retire_age,
                        life_expectancy: args.life_expectancy,
                        inflation: args.inflation,
                        expected_return: args.expected_return,
                        corpus_needed: None,
                        created_at: None,
                    };
                    models::retirement::create(conn, &plan)?;
                    format.write_message(&mut stdout, "Retirement plan created")?;
                }
                PlanSubCmd::List(args) => {
                    let plans = if let Some(eid) = args.entity_id {
                        models::retirement::list_by_entity(conn, &eid)?
                    } else {
                        models::retirement::list_all(conn)?
                    };
                    format.write(&mut stdout, &plans, None)?;
                }
                PlanSubCmd::Get(args) => {
                    let plan = models::retirement::get(conn, &args.id)?;
                    format.write_single(&mut stdout, &plan)?;
                }
                PlanSubCmd::Delete(args) => {
                    models::retirement::delete(conn, &args.id)?;
                    format.write_message(&mut stdout, &format!("Retirement plan {} deleted", args.id))?;
                }
            }
        }
    }
    Ok(())
}
