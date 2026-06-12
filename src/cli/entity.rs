use clap::{Args, Subcommand};
use crate::core::output::OutputFormat;
use crate::models;

#[derive(Args)]
pub struct EntityCmd {
    #[command(subcommand)]
    pub subcommand: EntitySubCmd,
}

#[derive(Subcommand)]
pub enum EntitySubCmd {
    #[command(about = "Create a new entity")]
    Create(EntityCreateArgs),

    #[command(about = "List entities")]
    List(EntityListArgs),

    #[command(about = "Get entity details")]
    Get(EntityGetArgs),

    #[command(about = "Update entity status")]
    Status(EntityStatusArgs),

    #[command(about = "Add member to entity (e.g., HUF coparcener)")]
    AddMember(EntityAddMemberArgs),

    #[command(about = "List members of an entity")]
    ListMembers(EntityListMembersArgs),
}

#[derive(Args)]
pub struct EntityCreateArgs {
    #[arg(long)]
    pub id: String,

    #[arg(long)]
    pub name: String,

    #[arg(long)]
    pub r#type: String,

    #[arg(long)]
    pub pan: Option<String>,

    #[arg(long)]
    pub aadhaar: Option<String>,

    #[arg(long)]
    pub dob: Option<String>,

    #[arg(long)]
    pub parent_entity_id: Option<String>,
}
#[derive(Args)]
pub struct EntityListArgs {
    #[arg(long)]
    pub r#type: Option<String>,
}

#[derive(Args)]
pub struct EntityGetArgs {
    pub id: String,
}

#[derive(Args)]
pub struct EntityStatusArgs {
    pub id: String,

    #[arg(long)]
    pub status: String,

    #[arg(long)]
    pub dod: Option<String>,
}

#[derive(Args)]
pub struct EntityAddMemberArgs {
    #[arg(long = "entity")]
    pub entity_id: String,

    #[arg(long = "member")]
    pub member_entity_id: String,

    #[arg(long)]
    pub role: String,
}

#[derive(Args)]
pub struct EntityListMembersArgs {
    #[arg(long = "entity")]
    pub entity_id: String,
}

pub fn run(cmd: EntitySubCmd, format: &OutputFormat, conn: &rusqlite::Connection) -> anyhow::Result<()> {
    let mut stdout = std::io::stdout();

    match cmd {
        EntitySubCmd::Create(args) => {
            let entity = models::entity::Entity {
                id: args.id,
                name: args.name,
                entity_type: args.r#type,
                pan: args.pan,
                aadhaar: args.aadhaar,
                dob: args.dob,
                status: "active".to_string(),
                dod: None,
                parent_entity_id: args.parent_entity_id,
                created_at: None,
            };
            models::entity::create(conn, &entity)?;
            format.write_message(&mut stdout, "Entity created successfully")?;
        }
        EntitySubCmd::List(args) => {
            let entities = if let Some(t) = &args.r#type {
                models::entity::list_by_type(conn, t)?
            } else {
                models::entity::list(conn)?
            };
            format.write(&mut stdout, &entities, None)?;
        }
        EntitySubCmd::Get(args) => {
            let entity = models::entity::get(conn, &args.id)?;
            format.write_single(&mut stdout, &entity)?;
        }
        EntitySubCmd::Status(args) => {
            models::entity::update_status(conn, &args.id, &args.status, args.dod.as_deref())?;
            format.write_message(&mut stdout, "Entity status updated")?;
        }
        EntitySubCmd::AddMember(args) => {
            models::entity::add_member(conn, &args.entity_id, &args.member_entity_id, &args.role)?;
            format.write_message(&mut stdout, "Member added to entity")?;
        }
        EntitySubCmd::ListMembers(args) => {
            let members = models::entity::list_members(conn, &args.entity_id)?;
            format.write_raw_json(&mut stdout, &serde_json::Value::Array(members))?;
        }
    }
    Ok(())
}
