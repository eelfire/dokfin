use clap::{Args, Subcommand};
use crate::core::output::OutputFormat;
use crate::core::db;

#[derive(Args)]
pub struct ConfigCmd {
    #[command(subcommand)]
    pub subcommand: ConfigSubCmd,
}

#[derive(Subcommand, Clone)]
pub enum ConfigSubCmd {
    #[command(about = "Initialize new dokfin database")]
    Init(ConfigInitArgs),

    #[command(about = "Load Shah Parivaar demo database")]
    SeedDemo(ConfigSeedDemoArgs),
}

#[derive(Args, Clone)]
pub struct ConfigInitArgs {
    #[arg(long, default_value_t = false)]
    pub force: bool,
}

#[derive(Args, Clone)]
pub struct ConfigSeedDemoArgs {
    #[arg(long, default_value_t = false)]
    pub force: bool,
}

impl Default for ConfigInitArgs {
    fn default() -> Self { Self { force: false } }
}

impl Default for ConfigSeedDemoArgs {
    fn default() -> Self { Self { force: false } }
}

pub fn run(cmd: ConfigSubCmd, format: &OutputFormat, out: &mut dyn std::io::Write) -> anyhow::Result<()> {

    match cmd {
        ConfigSubCmd::Init(args) => {
            let db_path = crate::get_db_path();

            if db_path.exists() && !args.force {
                format.write_message(out, &format!("Database already exists at {}", db_path.display()))?;
                return Ok(());
            }

            if let Some(parent) = db_path.parent() {
                std::fs::create_dir_all(parent)?;
            }

            let conn = crate::get_connection()?;
            db::initialize(&conn)?;

            format.write_message(out, &format!("Database initialized at {}", db_path.display()))?;
        }
        ConfigSubCmd::SeedDemo(args) => {
            let db_path = crate::get_db_path();

            if db_path.exists() && !args.force {
                format.write_message(out, &format!(
                    "Database already exists at {}. Pass --force to overwrite.",
                    db_path.display()
                ))?;
                return Ok(());
            }

            if let Some(parent) = db_path.parent() {
                std::fs::create_dir_all(parent)?;
            }

            if db_path.exists() {
                std::fs::remove_file(&db_path)?;
            }

            let conn = rusqlite::Connection::open(&db_path)?;
            db::initialize(&conn)?;
            conn.execute_batch(include_str!("../../demo/seed.sql"))?;

            format.write_message(out, &format!("Demo database loaded at {}", db_path.display()))?;
        }
    }
    Ok(())
}
