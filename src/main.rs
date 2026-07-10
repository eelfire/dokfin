use clap::Parser;
use std::path::PathBuf;
use std::process;

use dokfin::cli::{config::ConfigSubCmd, dispatch, Cli, Commands};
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
    let mut stdout = std::io::stdout();

    if let Commands::Config(ref cmd) = cli.command {
        if matches!(cmd.subcommand, ConfigSubCmd::Init(_) | ConfigSubCmd::SeedDemo(_)) {
            return dokfin::cli::config::run(cmd.subcommand.clone(), &format, &mut stdout);
        }
    }

    let db_path = dokfin::get_db_path();
    if !db_path.exists() {
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
    }

    let conn = dokfin::get_connection()?;
    db::initialize(&conn)?;

    if let Commands::Serve(args) = cli.command {
        return dokfin::cli::serve::run(args, conn);
    }

    dispatch(cli.command, &format, &conn, &mut stdout)
}
