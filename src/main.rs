use clap::Parser;
use std::path::PathBuf;
use std::process;

use dokfin::cli::{Cli, Commands};
use dokfin::core::{db, errors::DokfinError};

fn main() {
    if let Err(e) = run() {
        let exit_code = match e.downcast_ref::<DokfinError>() {
            Some(de) => de.exit_code(),
            None => 3,
        };
        eprintln!("Error: {e}");
        process::exit(exit_code);
    }
}

fn run() -> anyhow::Result<()> {
    let cli = Cli::parse();

    if let Some(ref db_path) = cli.db_path {
        dokfin::set_db_path(PathBuf::from(db_path));
    }

    let format = cli.output_format();

    if matches!(cli.command, Commands::Config(dokfin::cli::config::ConfigCmd {
        subcommand: dokfin::cli::config::ConfigSubCmd::Init(_)
    })) {
        return dokfin::cli::config::run(
            dokfin::cli::config::ConfigSubCmd::Init(Default::default()),
            &format,
        );
    }

    let db_path = dokfin::get_db_path();
    if !db_path.exists() {
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
    }

    let conn = dokfin::get_connection()?;
    db::initialize(&conn)?;

    match cli.command {
        Commands::Entity(cmd) => dokfin::cli::entity::run(cmd.subcommand, &format, &conn)?,
        Commands::Config(cmd) => dokfin::cli::config::run(cmd.subcommand, &format)?,
        Commands::Family(cmd) => dokfin::cli::family::run(cmd.subcommand, &format, &conn)?,
        Commands::Ledger(cmd) => dokfin::cli::ledger::run(cmd.subcommand, &format, &conn)?,
        Commands::Portfolio(cmd) => dokfin::cli::portfolio::run(cmd.subcommand, &format, &conn)?,
        Commands::Report(cmd) => dokfin::cli::report::run(cmd.subcommand, &format, &conn)?,
        Commands::Docs(cmd) => dokfin::cli::docs::run(cmd.subcommand, &format, &conn)?,
        Commands::Sync(cmd) => dokfin::cli::sync::run(cmd.subcommand, &format, &conn)?,
        Commands::Loan(cmd) => dokfin::cli::loan::run(cmd.subcommand, &format, &conn)?,
        Commands::Insurance(cmd) => dokfin::cli::insurance::run(cmd.subcommand, &format, &conn)?,
        Commands::Goal(cmd) => dokfin::cli::goal::run(cmd.subcommand, &format, &conn)?,
        Commands::Realestate(cmd) => dokfin::cli::realestate::run(cmd.subcommand, &format, &conn)?,
        Commands::Tax(cmd) => dokfin::cli::tax::run(cmd.subcommand, &format, &conn)?,
        Commands::Budget(cmd) => dokfin::cli::budget::run(cmd.subcommand, &format, &conn)?,
        Commands::Invoice(cmd) => dokfin::cli::invoice::run(cmd.subcommand, &format, &conn)?,
        Commands::Snapshot(cmd) => dokfin::cli::snapshot::run(cmd.subcommand, &format, &conn)?,
        Commands::Retirement(cmd) => dokfin::cli::retirement::run(cmd.subcommand, &format, &conn)?,
        Commands::Backup(cmd) => dokfin::cli::backup::run(cmd.subcommand, &format, &conn)?,
        Commands::Sip(cmd) => dokfin::cli::sip::run(cmd.subcommand, &format, &conn)?,
        Commands::Chit(cmd) => dokfin::cli::chit::run(cmd.subcommand, &format, &conn)?,
        Commands::Expense(cmd) => dokfin::cli::expense::run(cmd.subcommand, &format, &conn)?,
    }

    Ok(())
}
