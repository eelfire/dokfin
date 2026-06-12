use clap::{Args, Subcommand};
use crate::core::output::OutputFormat;
use crate::models;

#[derive(Args)]
pub struct DocsCmd {
    #[command(subcommand)]
    pub subcommand: DocsSubCmd,
}

#[derive(Subcommand)]
pub enum DocsSubCmd {
    #[command(about = "Add a document to the catalog")]
    Add(DocsAddArgs),

    #[command(about = "List documents")]
    List(DocsListArgs),

    #[command(about = "Get document details")]
    Get(DocsGetArgs),

    #[command(about = "Show upcoming document reminders")]
    Reminders(DocsRemindersArgs),
}

#[derive(Args)]
pub struct DocsAddArgs {
    #[arg(long)]
    pub id: String,

    #[arg(long)]
    pub path: String,

    #[arg(long)]
    pub category: String,

    #[arg(long)]
    pub entity_id: Option<String>,

    #[arg(long)]
    pub original_name: Option<String>,

    #[arg(long, value_delimiter = ',')]
    pub tags: Vec<String>,
}

#[derive(Args)]
pub struct DocsListArgs {
    #[arg(long)]
    pub category: Option<String>,

    #[arg(long)]
    pub tag: Option<String>,
}

#[derive(Args)]
pub struct DocsGetArgs {
    pub id: String,
}

#[derive(Args)]
pub struct DocsRemindersArgs {
    #[arg(long, default_value = "30")]
    pub days: i64,
}

pub fn run(cmd: DocsSubCmd, format: &OutputFormat, conn: &rusqlite::Connection) -> anyhow::Result<()> {
    let mut stdout = std::io::stdout();

    match cmd {
        DocsSubCmd::Add(args) => {
            let doc = models::document::Document {
                id: args.id,
                file_path: args.path,
                original_name: args.original_name,
                category: args.category,
                entity_id: args.entity_id,
                added_date: None,
                encrypted: false,
                tags: args.tags,
                created_at: None,
            };
            models::document::create(conn, &doc)?;
            format.write_message(&mut stdout, "Document added successfully")?;
        }
        DocsSubCmd::List(args) => {
            let docs = if let Some(cat) = args.category {
                models::document::list_by_category(conn, &cat)?
            } else if let Some(tag) = args.tag {
                models::document::list_by_tag(conn, &tag)?
            } else {
                models::document::list_all(conn)?
            };
            format.write(&mut stdout, &docs, None)?;
        }
        DocsSubCmd::Get(args) => {
            let doc = models::document::get(conn, &args.id)?;
            format.write_single(&mut stdout, &doc)?;
        }
        DocsSubCmd::Reminders(args) => {
            let reminders = models::document::upcoming_reminders(conn, args.days)?;
            format.write(&mut stdout, &reminders, None)?;
        }
    }
    Ok(())
}
