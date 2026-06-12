use clap::{Args, Subcommand};
use crate::core::output::OutputFormat;
use crate::models;

#[derive(Args)]
pub struct LoanCmd {
    #[command(subcommand)]
    pub subcommand: LoanSubCmd,
}

#[derive(Subcommand)]
pub enum LoanSubCmd {
    #[command(about = "List all loans")]
    List,

    #[command(about = "Show loan details")]
    Get(LoanGetArgs),

    #[command(about = "Generate amortization schedule")]
    Schedule(LoanScheduleArgs),

    #[command(about = "Compare prepayment options (EMI vs tenure)")]
    Whatif(LoanWhatifArgs),

    #[command(about = "Show loan status with progress")]
    Status(LoanStatusArgs),
}

#[derive(Args)]
pub struct LoanGetArgs {
    pub id: String,
}

#[derive(Args)]
pub struct LoanScheduleArgs {
    pub id: String,

    #[arg(long, default_value = "12")]
    pub months: i64,
}

#[derive(Args)]
pub struct LoanWhatifArgs {
    pub id: String,

    #[arg(long)]
    pub prepayment: f64,
}

#[derive(Args)]
pub struct LoanStatusArgs {
    pub id: String,
}

fn find_loan(conn: &rusqlite::Connection, id: &str) -> anyhow::Result<models::loan::LoanInfo> {
    let loans = models::loan::list_all(conn)?;
    loans.into_iter()
        .find(|l| l.id == id)
        .ok_or_else(|| anyhow::anyhow!("Loan '{}' not found", id))
}

pub fn run(cmd: LoanSubCmd, format: &OutputFormat, conn: &rusqlite::Connection) -> anyhow::Result<()> {
    let mut stdout = std::io::stdout();

    match cmd {
        LoanSubCmd::List => {
            let loans = models::loan::list_all(conn)?;
            format.write(&mut stdout, &loans, None)?;
        }
        LoanSubCmd::Get(args) => {
            let loan = find_loan(conn, &args.id)?;
            format.write_single(&mut stdout, &loan)?;
        }
        LoanSubCmd::Schedule(args) => {
            let loan = find_loan(conn, &args.id)?;
            let remaining = loan.remaining_principal.unwrap_or(loan.principal);
            let emi = loan.emi.unwrap_or_else(|| {
                let monthly_rate = loan.rate_pa / 12.0 / 100.0;
                if monthly_rate > 0.0 {
                    remaining * monthly_rate * (1.0 + monthly_rate).powi(loan.tenure_months as i32)
                        / ((1.0 + monthly_rate).powi(loan.tenure_months as i32) - 1.0)
                } else {
                    remaining / loan.tenure_months as f64
                }
            });
            let mut schedule = models::loan::generate_schedule(remaining, loan.rate_pa, emi);
            schedule.truncate(args.months as usize);
            format.write(&mut stdout, &schedule, None)?;
        }
        LoanSubCmd::Whatif(args) => {
            let loan = find_loan(conn, &args.id)?;
            let remaining = loan.remaining_principal.unwrap_or(loan.principal);
            let tenure = loan.tenure_months;
            let rate = loan.rate_pa;
            let monthly_rate = rate / 12.0 / 100.0;

            let current_emi = if monthly_rate > 0.0 {
                remaining * monthly_rate * (1.0 + monthly_rate).powi(tenure as i32)
                    / ((1.0 + monthly_rate).powi(tenure as i32) - 1.0)
            } else {
                remaining / tenure as f64
            };
            let total_interest_current = current_emi * tenure as f64 - remaining;

            let new_principal = remaining - args.prepayment;

            let new_emi = if monthly_rate > 0.0 && new_principal > 0.0 {
                new_principal * monthly_rate * (1.0 + monthly_rate).powi(tenure as i32)
                    / ((1.0 + monthly_rate).powi(tenure as i32) - 1.0)
            } else {
                new_principal / tenure as f64
            };
            let interest_reduce_emi = new_emi * tenure as f64 - new_principal;
            let savings_emi = total_interest_current - interest_reduce_emi;

            let new_tenure = if current_emi > 0.0 && monthly_rate > 0.0 && new_principal > 0.0 {
                let numer = 1.0 / (1.0 - (monthly_rate * new_principal / current_emi));
                (numer.ln() / (1.0 + monthly_rate).ln()).ceil() as i64
            } else {
                ((new_principal / current_emi).ceil()) as i64
            };
            let new_tenure = new_tenure.max(1);
            let interest_reduce_tenure = current_emi * new_tenure as f64 - new_principal;
            let savings_tenure = total_interest_current - interest_reduce_tenure;

            let result = serde_json::json!({
                "loan_id": args.id,
                "prepayment": args.prepayment,
                "remaining_before": remaining,
                "remaining_after": new_principal,
                "reduce_emi": {
                    "new_emi": (new_emi * 100.0).round() / 100.0,
                    "emi_reduction": ((current_emi - new_emi) * 100.0).round() / 100.0,
                    "tenure_unchanged": tenure,
                    "interest_saved": (savings_emi * 100.0).round() / 100.0
                },
                "reduce_tenure": {
                    "new_tenure_months": new_tenure,
                    "tenure_reduction": tenure - new_tenure,
                    "emi_unchanged": (current_emi * 100.0).round() / 100.0,
                    "interest_saved": (savings_tenure * 100.0).round() / 100.0
                },
                "recommendation": if savings_tenure > savings_emi { "reduce_tenure" } else { "reduce_emi" }
            });
            format.write_raw_json(&mut stdout, &result)?;
        }
        LoanSubCmd::Status(args) => {
            let loan = find_loan(conn, &args.id)?;
            let remaining = loan.remaining_principal.unwrap_or(loan.principal);
            let total_paid = loan.principal - remaining;
            let percent_paid = if loan.principal > 0.0 {
                ((total_paid / loan.principal) * 1000.0).round() / 10.0
            } else { 0.0 };

            let result = serde_json::json!({
                "id": loan.id,
                "type": loan.loan_type,
                "lender": loan.lender,
                "original_principal": loan.principal,
                "remaining_principal": remaining,
                "total_paid": total_paid,
                "percent_paid": percent_paid,
                "emi": loan.emi,
                "rate_pa": loan.rate_pa,
                "status": loan.status
            });
            format.write_raw_json(&mut stdout, &result)?;
        }
    }
    Ok(())
}
