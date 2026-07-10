pub mod entity;
pub mod config;
pub mod family;
pub mod ledger;
pub mod portfolio;
pub mod report;
pub mod docs;
pub mod sync;
pub mod loan;
pub mod insurance;
pub mod goal;
pub mod realestate;
pub mod tax;
pub mod budget;
pub mod invoice;
pub mod snapshot;
pub mod retirement;
pub mod backup;
pub mod sip;
pub mod chit;
pub mod expense;
pub mod serve;

use clap::{Parser, Subcommand};
use crate::core::output::OutputFormat;

#[derive(Parser)]
#[command(name = "dokfin", about = "Everything finance CLI for Gujarati households")]
#[command(version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    #[arg(short = 'f', long = "format", global = true, default_value = "json")]
    pub format: String,

    #[arg(short = 'D', long = "db", global = true)]
    pub db_path: Option<String>,
}

impl Cli {
    pub fn output_format(&self) -> OutputFormat {
        OutputFormat::from_str(&self.format)
    }
}

#[derive(Subcommand)]
pub enum Commands {
    #[command(about = "Manage entities (individuals, HUF, companies)")]
    Entity(entity::EntityCmd),

    #[command(about = "Configure dokfin settings")]
    Config(config::ConfigCmd),

    #[command(about = "Manage family members")]
    Family(family::FamilyCmd),

    #[command(about = "Double-entry accounting ledger")]
    Ledger(ledger::LedgerCmd),

    #[command(about = "Investment portfolio (stocks, MF, gold, FD, PPF)")]
    Portfolio(portfolio::PortfolioCmd),

    #[command(about = "Financial reports (net worth, P&L, allocation, aggregate)")]
    Report(report::ReportCmd),

    #[command(about = "Document catalog and reminders")]
    Docs(docs::DocsCmd),

    #[command(about = "Sync data from external sources")]
    Sync(sync::SyncCmd),

    #[command(about = "Loan management (EMI, schedule, prepayment)")]
    Loan(loan::LoanCmd),

    #[command(about = "Insurance policies and premiums")]
    Insurance(insurance::InsuranceCmd),

    #[command(about = "Financial goals tracking")]
    Goal(goal::GoalCmd),

    #[command(about = "Real estate properties and rent")]
    Realestate(realestate::RealestateCmd),

    #[command(about = "Tax planning (capital gains, 80C, TDS)")]
    Tax(tax::TaxCmd),

    #[command(about = "Budget management with Gujarati templates")]
    Budget(budget::BudgetCmd),

    #[command(about = "GST invoices for businesses")]
    Invoice(invoice::InvoiceCmd),

    #[command(about = "Net worth snapshots and history")]
    Snapshot(snapshot::SnapshotCmd),

    #[command(about = "Retirement planning and calculators")]
    Retirement(retirement::RetirementCmd),

    #[command(about = "Database backup and restore")]
    Backup(backup::BackupCmd),

    #[command(about = "SIP tracking and mutual fund NAV")]
    Sip(sip::SipCmd),

    #[command(about = "Chit fund management")]
    Chit(chit::ChitCmd),

    #[command(about = "Expense splits and settlement")]
    Expense(expense::ExpenseCmd),

    #[command(about = "Run the web server (API + static frontend)")]
    Serve(serve::ServeArgs),
}

/// Runs a parsed command against `conn`, writing output to `out`. Shared by the CLI
/// binary and `dokfin serve` so both surfaces enforce identical validation/invariants.
pub fn dispatch(
    command: Commands,
    format: &OutputFormat,
    conn: &rusqlite::Connection,
    out: &mut dyn std::io::Write,
) -> anyhow::Result<()> {
    match command {
        Commands::Entity(cmd) => entity::run(cmd.subcommand, format, conn, out),
        Commands::Config(cmd) => config::run_with_conn(cmd.subcommand, format, conn, out),
        Commands::Family(cmd) => family::run(cmd.subcommand, format, conn, out),
        Commands::Ledger(cmd) => ledger::run(cmd.subcommand, format, conn, out),
        Commands::Portfolio(cmd) => portfolio::run(cmd.subcommand, format, conn, out),
        Commands::Report(cmd) => report::run(cmd.subcommand, format, conn, out),
        Commands::Docs(cmd) => docs::run(cmd.subcommand, format, conn, out),
        Commands::Sync(cmd) => sync::run(cmd.subcommand, format, conn, out),
        Commands::Loan(cmd) => loan::run(cmd.subcommand, format, conn, out),
        Commands::Insurance(cmd) => insurance::run(cmd.subcommand, format, conn, out),
        Commands::Goal(cmd) => goal::run(cmd.subcommand, format, conn, out),
        Commands::Realestate(cmd) => realestate::run(cmd.subcommand, format, conn, out),
        Commands::Tax(cmd) => tax::run(cmd.subcommand, format, conn, out),
        Commands::Budget(cmd) => budget::run(cmd.subcommand, format, conn, out),
        Commands::Invoice(cmd) => invoice::run(cmd.subcommand, format, conn, out),
        Commands::Snapshot(cmd) => snapshot::run(cmd.subcommand, format, conn, out),
        Commands::Retirement(cmd) => retirement::run(cmd.subcommand, format, conn, out),
        Commands::Backup(cmd) => backup::run(cmd.subcommand, format, conn, out),
        Commands::Sip(cmd) => sip::run(cmd.subcommand, format, conn, out),
        Commands::Chit(cmd) => chit::run(cmd.subcommand, format, conn, out),
        Commands::Expense(cmd) => expense::run(cmd.subcommand, format, conn, out),
        Commands::Serve(_) => unreachable!("Commands::Serve is handled in main.rs before dispatch"),
    }
}
