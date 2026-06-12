use clap::{Args, Subcommand};
use crate::core::output::OutputFormat;
use crate::models;

#[derive(Args)]
pub struct RealestateCmd {
    #[command(subcommand)]
    pub subcommand: RealestateSubCmd,
}

#[derive(Subcommand)]
pub enum RealestateSubCmd {
    #[command(about = "List properties")]
    List(RealestateListArgs),
}

#[derive(Args, Default)]
pub struct RealestateListArgs {
    #[arg(long)]
    pub r#type: Option<String>,
}

pub fn run(cmd: RealestateSubCmd, format: &OutputFormat, conn: &rusqlite::Connection) -> anyhow::Result<()> {
    let mut stdout = std::io::stdout();

    match cmd {
        RealestateSubCmd::List(_) => {
            let props = models::property::list_all(conn)?;
            format.write(&mut stdout, &props, None)?;
        }
    }
    Ok(())
}
