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

    #[command(about = "Set a configuration value")]
    Set(ConfigSetArgs),

    #[command(about = "Show current configuration values")]
    Show,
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

#[derive(Args, Clone)]
pub struct ConfigSetArgs {
    #[arg(long)]
    pub fiscal_year_start: Option<String>,
}

impl Default for ConfigInitArgs {
    fn default() -> Self { Self { force: false } }
}

impl Default for ConfigSeedDemoArgs {
    fn default() -> Self { Self { force: false } }
}

// `Init`/`SeedDemo` create or replace the database file itself, so they must run
// before any connection exists — main.rs calls this fn directly, before opening one.
// `Set`/`Show` operate on an already-open, already-initialized connection instead;
// they're only reachable through `run_with_conn` (see dispatch() in cli/mod.rs).
pub fn run(cmd: ConfigSubCmd, format: &OutputFormat, out: &mut dyn std::io::Write) -> anyhow::Result<()> {
    match cmd {
        ConfigSubCmd::Init(args) => run_init(args, format, out),
        ConfigSubCmd::SeedDemo(args) => run_seed_demo(args, format, out),
        ConfigSubCmd::Set(_) | ConfigSubCmd::Show => {
            unreachable!("Config::Set/Show require an open connection; use run_with_conn")
        }
    }
}

pub fn run_with_conn(
    cmd: ConfigSubCmd,
    format: &OutputFormat,
    conn: &rusqlite::Connection,
    out: &mut dyn std::io::Write,
) -> anyhow::Result<()> {
    match cmd {
        ConfigSubCmd::Init(args) => run_init(args, format, out),
        ConfigSubCmd::SeedDemo(args) => run_seed_demo(args, format, out),
        ConfigSubCmd::Set(args) => {
            if let Some(v) = &args.fiscal_year_start {
                conn.execute(
                    "INSERT INTO settings (key, value, updated_at) VALUES ('fiscal_year_start', ?1, datetime('now')) \
                     ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = datetime('now')",
                    rusqlite::params![v],
                )?;
            }
            format.write_message(out, "Settings updated")?;
            Ok(())
        }
        ConfigSubCmd::Show => {
            let mut stmt = conn.prepare("SELECT key, value FROM settings")?;
            let rows = stmt.query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })?;
            let mut map = serde_json::Map::new();
            for row in rows {
                let (key, value) = row?;
                map.insert(key, serde_json::Value::String(value));
            }
            format.write_raw_json(out, &serde_json::Value::Object(map))?;
            Ok(())
        }
    }
}

fn run_init(args: ConfigInitArgs, format: &OutputFormat, out: &mut dyn std::io::Write) -> anyhow::Result<()> {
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
    Ok(())
}

fn run_seed_demo(args: ConfigSeedDemoArgs, format: &OutputFormat, out: &mut dyn std::io::Write) -> anyhow::Result<()> {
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
    Ok(())
}
