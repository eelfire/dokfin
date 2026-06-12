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
pub struct ExpenseShowArgs {
    pub id: String,
}

pub fn run(cmd: ExpenseSubCmd, format: &OutputFormat, conn: &rusqlite::Connection) -> anyhow::Result<()> {
    let mut stdout = std::io::stdout();
    match cmd {
        ExpenseSubCmd::List => {
            let splits = models::expense_split::list_all(conn)?;
            format.write(&mut stdout, &splits, None)?;
        }
        ExpenseSubCmd::Show(args) => {
            let lines = models::expense_split::get_lines(conn, &args.id)?;
            format.write_raw_json(&mut stdout, &serde_json::Value::Array(lines))?;
        }
        ExpenseSubCmd::Settle(args) => {
            models::expense_split::settle(conn, &args.id)?;
            format.write_message(&mut stdout, &format!("Split {} settled", args.id))?;
        }
        ExpenseSubCmd::Settlement => {
            let report = models::expense_split::settlement_report(conn)?;
            format.write_raw_json(&mut stdout, &serde_json::Value::Array(report))?;
        }
    }
    Ok(())
}
