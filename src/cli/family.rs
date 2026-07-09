use clap::{Args, Subcommand};
use crate::core::output::OutputFormat;
use crate::models;

#[derive(Args)]
pub struct FamilyCmd {
    #[command(subcommand)]
    pub subcommand: FamilySubCmd,
}

#[derive(Subcommand)]
pub enum FamilySubCmd {
    #[command(about = "Create a new family member")]
    Create(FamilyCreateArgs),

    #[command(about = "List all family members")]
    List,

    #[command(about = "Get family member details")]
    Get(FamilyGetArgs),

    #[command(about = "Update family member status")]
    Status(FamilyStatusArgs),

    #[command(about = "Update family member fields")]
    Update(FamilyUpdateArgs),

    #[command(about = "Delete a family member")]
    Delete(FamilyDeleteArgs),
}

#[derive(Args, Default)]
pub struct FamilyCreateArgs {
    #[arg(long)]
    pub id: String,

    #[arg(long)]
    pub name: String,

    #[arg(long)]
    pub entity_id: Option<String>,

    #[arg(long)]
    pub pan: Option<String>,

    #[arg(long)]
    pub dob: Option<String>,

    #[arg(long)]
    pub relation: String,
}

#[derive(Args)]
pub struct FamilyGetArgs {
    pub id: String,
}

#[derive(Args)]
pub struct FamilyStatusArgs {
    pub id: String,

    #[arg(long)]
    pub status: String,
}

#[derive(Args)]
pub struct FamilyUpdateArgs {
    pub id: String,

    #[arg(long)]
    pub name: Option<String>,

    #[arg(long)]
    pub entity_id: Option<String>,

    #[arg(long)]
    pub pan: Option<String>,

    #[arg(long)]
    pub dob: Option<String>,

    #[arg(long)]
    pub relation: Option<String>,
}

#[derive(Args)]
pub struct FamilyDeleteArgs {
    pub id: String,
}

pub fn run(cmd: FamilySubCmd, format: &OutputFormat, conn: &rusqlite::Connection, out: &mut dyn std::io::Write) -> anyhow::Result<()> {

    match cmd {
        FamilySubCmd::Create(args) => {
            let member = models::family::FamilyMember {
                id: args.id,
                entity_id: args.entity_id,
                name: args.name,
                pan: args.pan,
                dob: args.dob,
                relation: args.relation,
                status: "active".to_string(),
                created_at: None,
            };
            models::family::create(conn, &member)?;
            format.write_message(out, "Family member created successfully")?;
        }
        FamilySubCmd::List => {
            let members = models::family::list_all(conn)?;
            format.write(out, &members)?;
        }
        FamilySubCmd::Get(args) => {
            let member = models::family::get(conn, &args.id)?;
            format.write_single(out, &member)?;
        }
        FamilySubCmd::Status(args) => {
            models::family::update_status(conn, &args.id, &args.status)?;
            format.write_message(out, "Family member status updated")?;
        }
        FamilySubCmd::Update(args) => {
            models::family::update(
                conn,
                &args.id,
                args.name.as_deref(),
                args.entity_id.as_deref(),
                args.pan.as_deref(),
                args.dob.as_deref(),
                args.relation.as_deref(),
            )?;
            format.write_message(out, "Family member updated successfully")?;
        }
        FamilySubCmd::Delete(args) => {
            models::family::delete(conn, &args.id)?;
            format.write_message(out, "Family member deleted successfully")?;
        }
    }
    Ok(())
}
