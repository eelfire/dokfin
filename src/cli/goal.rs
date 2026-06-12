use clap::{Args, Subcommand};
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

pub fn run(cmd: GoalSubCmd, format: &OutputFormat, conn: &rusqlite::Connection) -> anyhow::Result<()> {
    let mut stdout = std::io::stdout();

    match cmd {
        GoalSubCmd::List(args) => {
            let goals = if let Some(entity) = args.entity {
                models::goal::list_by_entity(conn, &entity)?
            } else {
                models::goal::list_all(conn)?
            };
            format.write(&mut stdout, &goals, None)?;
        }
        GoalSubCmd::Create(args) => {
            use rusqlite::params;
            conn.execute(
                "INSERT INTO goals (id, entity_id, name, target_amount, current_amount, target_date, status) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'active')",
                params![args.id, args.entity_id, args.name, args.target_amount, args.current_amount, args.target_date],
            )?;
            format.write_message(&mut stdout, "Goal created successfully")?;
        }
    }
    Ok(())
}
