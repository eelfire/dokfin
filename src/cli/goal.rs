use clap::{Args, Subcommand};
use crate::core::errors::DokfinError;
use crate::core::output::OutputFormat;
use crate::models;

#[derive(Args)]
pub struct GoalCmd {
    #[command(subcommand)]
    pub subcommand: GoalSubCmd,
}

#[derive(Subcommand)]
pub enum GoalSubCmd {
    #[command(about = "List financial goals")]
    List(GoalListArgs),

    #[command(about = "Create a new goal")]
    Create(GoalCreateArgs),

    #[command(about = "Update goal fields")]
    Update(GoalUpdateArgs),

    #[command(about = "Delete a goal")]
    Delete(GoalDeleteArgs),
}

#[derive(Args)]
pub struct GoalListArgs {
    #[arg(long)]
    pub entity: Option<String>,
}

#[derive(Args)]
pub struct GoalCreateArgs {
    #[arg(long)]
    pub id: String,

    #[arg(long)]
    pub name: String,

    #[arg(long)]
    pub entity_id: Option<String>,

    #[arg(long)]
    pub target_amount: f64,

    #[arg(long)]
    pub target_date: String,

    #[arg(long, default_value = "0")]
    pub current_amount: f64,
}

#[derive(Args)]
pub struct GoalUpdateArgs {
    pub id: String,

    #[arg(long)]
    pub name: Option<String>,

    #[arg(long)]
    pub entity_id: Option<String>,

    #[arg(long)]
    pub target_amount: Option<f64>,

    #[arg(long)]
    pub target_date: Option<String>,

    #[arg(long)]
    pub current_amount: Option<f64>,
}

#[derive(Args)]
pub struct GoalDeleteArgs {
    pub id: String,
}

pub fn run(cmd: GoalSubCmd, format: &OutputFormat, conn: &rusqlite::Connection, out: &mut dyn std::io::Write) -> anyhow::Result<()> {

    match cmd {
        GoalSubCmd::List(args) => {
            let goals = if let Some(entity) = args.entity {
                models::goal::list_by_entity(conn, &entity)?
            } else {
                models::goal::list_all(conn)?
            };
            format.write(out, &goals)?;
        }
        GoalSubCmd::Create(args) => {
            use rusqlite::params;
            conn.execute(
                "INSERT INTO goals (id, entity_id, name, target_amount, current_amount, target_date, status) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'active')",
                params![args.id, args.entity_id, args.name, args.target_amount, args.current_amount, args.target_date],
            )?;
            format.write_message(out, "Goal created successfully")?;
        }
        GoalSubCmd::Update(args) => {
            use rusqlite::params;
            let updated = conn.execute(
                "UPDATE goals SET \
                 name = COALESCE(?1, name), \
                 entity_id = COALESCE(?2, entity_id), \
                 target_amount = COALESCE(?3, target_amount), \
                 target_date = COALESCE(?4, target_date), \
                 current_amount = COALESCE(?5, current_amount) \
                 WHERE id = ?6 AND archived_at IS NULL",
                params![args.name, args.entity_id, args.target_amount, args.target_date, args.current_amount, args.id],
            )?;
            if updated == 0 {
                return Err(DokfinError::NotFound(format!("Goal '{}' not found", args.id)).into());
            }
            format.write_message(out, "Goal updated successfully")?;
        }
        GoalSubCmd::Delete(args) => {
            use rusqlite::params;
            let updated = conn.execute(
                "UPDATE goals SET archived_at = datetime('now') WHERE id = ?1 AND archived_at IS NULL",
                params![args.id],
            )?;
            if updated == 0 {
                return Err(DokfinError::NotFound(format!("Goal '{}' not found", args.id)).into());
            }
            format.write_message(out, "Goal deleted successfully")?;
        }
    }
    Ok(())
}
