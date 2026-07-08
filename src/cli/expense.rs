use clap::{Args, Subcommand};
use crate::core::output::OutputFormat;
use crate::models;

#[derive(Args)]
pub struct ExpenseCmd {
    #[command(subcommand)]
    pub subcommand: ExpenseSubCmd,
}

#[derive(Subcommand)]
pub enum ExpenseSubCmd {
    #[command(about = "Create an expense split")]
    Create(ExpenseCreateArgs),
    #[command(about = "List expense splits")]
    List,
    #[command(about = "Show split details")]
    Show(ExpenseShowArgs),
    #[command(about = "Settle an expense split")]
    Settle(ExpenseShowArgs),
    #[command(about = "Show who owes whom")]
    Settlement,
}

#[derive(Args)]
pub struct ExpenseCreateArgs {
    #[arg(long)]
    pub id: String,
    #[arg(long)]
    pub name: String,
    #[arg(long)]
    pub total: f64,
    #[arg(long = "paid-by")]
    pub paid_by: String,
    #[arg(long)]
    pub date: String,
    #[arg(long = "member")]
    pub members: Vec<String>,
}

#[derive(Args)]
pub struct ExpenseShowArgs {
    pub id: String,
}

pub fn run(cmd: ExpenseSubCmd, format: &OutputFormat, conn: &rusqlite::Connection, out: &mut dyn std::io::Write) -> anyhow::Result<()> {
    match cmd {
        ExpenseSubCmd::Create(args) => {
            let mut parsed = Vec::new();
            for m in &args.members {
                let (name, amt) = m.split_once(':').ok_or_else(|| anyhow::anyhow!("member must be name:amount"))?;
                parsed.push((name.to_string(), amt.parse::<f64>()?));
            }
            models::expense_split::create(conn, &args.id, &args.name, args.total, &args.paid_by, &args.date, &parsed)?;
            format.write_message(out, "Expense split created")?;
        }
        ExpenseSubCmd::List => {
            let splits = models::expense_split::list_all(conn)?;
            format.write(out, &splits)?;
        }
        ExpenseSubCmd::Show(args) => {
            let lines = models::expense_split::get_lines(conn, &args.id)?;
            format.write_raw_json(out, &serde_json::Value::Array(lines))?;
        }
        ExpenseSubCmd::Settle(args) => {
            models::expense_split::settle(conn, &args.id)?;
            format.write_message(out, &format!("Split {} settled", args.id))?;
        }
        ExpenseSubCmd::Settlement => {
            let report = models::expense_split::settlement_report(conn)?;
            format.write_raw_json(out, &serde_json::Value::Array(report))?;
        }
    }
    Ok(())
}
