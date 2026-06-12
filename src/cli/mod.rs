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

    #[arg(short = 'o', long = "output", global = true)]
    pub output_file: Option<String>,

    #[arg(short = 'v', long = "verbose", global = true, action = clap::ArgAction::Count)]
    pub verbose: u8,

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
}
