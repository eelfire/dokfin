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

    #[command(about = "Update entity fields")]
    Update(EntityUpdateArgs),

    #[command(about = "Delete an entity")]
    Delete(EntityDeleteArgs),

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
pub struct EntityUpdateArgs {
    pub id: String,

    #[arg(long)]
    pub name: Option<String>,

    #[arg(long)]
    pub r#type: Option<String>,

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
pub struct EntityDeleteArgs {
    pub id: String,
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

pub fn run(cmd: EntitySubCmd, format: &OutputFormat, conn: &rusqlite::Connection, out: &mut dyn std::io::Write) -> anyhow::Result<()> {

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
            format.write_message(out, "Entity created successfully")?;
        }
        EntitySubCmd::List(args) => {
            let entities = if let Some(t) = &args.r#type {
                models::entity::list_by_type(conn, t)?
            } else {
                models::entity::list(conn)?
            };
            format.write(out, &entities)?;
        }
        EntitySubCmd::Get(args) => {
            let entity = models::entity::get(conn, &args.id)?;
            format.write_single(out, &entity)?;
        }
        EntitySubCmd::Status(args) => {
            models::entity::update_status(conn, &args.id, &args.status, args.dod.as_deref())?;
            format.write_message(out, "Entity status updated")?;
        }
        EntitySubCmd::Update(args) => {
            models::entity::update(
                conn,
                &args.id,
                args.name.as_deref(),
                args.r#type.as_deref(),
                args.pan.as_deref(),
                args.aadhaar.as_deref(),
                args.dob.as_deref(),
                args.parent_entity_id.as_deref(),
            )?;
            format.write_message(out, "Entity updated successfully")?;
        }
        EntitySubCmd::Delete(args) => {
            models::entity::delete(conn, &args.id)?;
            format.write_message(out, "Entity deleted successfully")?;
        }
        EntitySubCmd::AddMember(args) => {
            models::entity::add_member(conn, &args.entity_id, &args.member_entity_id, &args.role)?;
            format.write_message(out, "Member added to entity")?;
        }
        EntitySubCmd::ListMembers(args) => {
            let members = models::entity::list_members(conn, &args.entity_id)?;
            format.write_raw_json(out, &serde_json::Value::Array(members))?;
        }
    }
    Ok(())
}
