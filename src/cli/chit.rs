use clap::{Args, Subcommand};
use crate::core::output::OutputFormat;
use crate::models;

#[derive(Args)]
pub struct ChitCmd {
    #[command(subcommand)]
    pub subcommand: ChitSubCmd,
}

#[derive(Subcommand)]
pub enum ChitSubCmd {
    #[command(about = "List chit funds")]
    List,
    #[command(about = "Show chit fund members")]
    Members(ChitIdArgs),
    #[command(about = "Show chit fund auctions")]
    Auctions(ChitIdArgs),
}

#[derive(Args)]
pub struct ChitIdArgs {
    pub id: String,
}

pub fn run(cmd: ChitSubCmd, format: &OutputFormat, conn: &rusqlite::Connection) -> anyhow::Result<()> {
    let mut stdout = std::io::stdout();
    match cmd {
        ChitSubCmd::List => {
            let chits = models::chit::list_all(conn)?;
            format.write(&mut stdout, &chits, None)?;
        }
        ChitSubCmd::Members(args) => {
            let members = models::chit::get_members(conn, &args.id)?;
            format.write_raw_json(&mut stdout, &serde_json::Value::Array(members))?;
        }
        ChitSubCmd::Auctions(args) => {
            let auctions = models::chit::get_auctions(conn, &args.id)?;
            format.write_raw_json(&mut stdout, &serde_json::Value::Array(auctions))?;
        }
    }
    Ok(())
}
