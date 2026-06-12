use clap::{Args, Subcommand};
use crate::core::output::OutputFormat;
use crate::core::db;

#[derive(Args)]
pub struct ConfigCmd {
    #[command(subcommand)]
    pub subcommand: ConfigSubCmd,
}

#[derive(Subcommand)]
pub enum ConfigSubCmd {
    #[command(about = "Initialize new dokfin database")]
    Init(ConfigInitArgs),
}

#[derive(Args)]
pub struct ConfigInitArgs {
    #[arg(long, default_value_t = false)]
    pub force: bool,
}

impl Default for ConfigInitArgs {
    fn default() -> Self { Self { force: false } }
}

pub fn run(cmd: ConfigSubCmd, format: &OutputFormat) -> anyhow::Result<()> {
    let mut stdout = std::io::stdout();

    match cmd {
        ConfigSubCmd::Init(args) => {
            let db_path = crate::get_db_path();

            if db_path.exists() && !args.force {
                format.write_message(&mut stdout, &format!("Database already exists at {}", db_path.display()))?;
                return Ok(());
            }

            if let Some(parent) = db_path.parent() {
                std::fs::create_dir_all(parent)?;
            }

            let conn = crate::get_connection()?;
            db::initialize(&conn)?;

            format.write_message(&mut stdout, &format!("Database initialized at {}", db_path.display()))?;
        }
    }
    Ok(())
}
