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
    #[command(about = "Create a chit fund")]
    Create(ChitCreateArgs),
    #[command(about = "Update chit fund fields")]
    Update(ChitUpdateArgs),
    #[command(about = "Delete a chit fund")]
    Delete(ChitDeleteArgs),
    #[command(about = "Add member to chit fund")]
    AddMember(ChitAddMemberArgs),
    #[command(about = "Record chit auction")]
    Auction(ChitAuctionArgs),
    #[command(about = "List chit funds")]
    List,
    #[command(about = "Show chit fund members")]
    Members(ChitIdArgs),
    #[command(about = "Show chit fund auctions")]
    Auctions(ChitIdArgs),
}

#[derive(Args)]
pub struct ChitCreateArgs {
    #[arg(long)] pub id: String,
    #[arg(long)] pub name: String,
    #[arg(long = "monthly-amount")] pub monthly_amount: f64,
    #[arg(long = "total-members")] pub total_members: i64,
    #[arg(long = "total-months")] pub total_months: i64,
    #[arg(long = "start-date")] pub start_date: String,
    #[arg(long = "entity-id")] pub entity_id: Option<String>,
}

#[derive(Args)]
pub struct ChitUpdateArgs {
    pub id: String,
    #[arg(long)] pub name: Option<String>,
    #[arg(long = "monthly-amount")] pub monthly_amount: Option<f64>,
    #[arg(long = "total-members")] pub total_members: Option<i64>,
    #[arg(long = "total-months")] pub total_months: Option<i64>,
    #[arg(long = "start-date")] pub start_date: Option<String>,
    #[arg(long = "entity-id")] pub entity_id: Option<String>,
}

#[derive(Args)]
pub struct ChitDeleteArgs {
    pub id: String,
}

#[derive(Args)]
pub struct ChitAddMemberArgs {
    pub id: String,
    #[arg(long)]
    pub name: String,
    #[arg(long)]
    pub contribution: f64,
}

#[derive(Args)]
pub struct ChitAuctionArgs {
    pub id: String,
    #[arg(long)]
    pub month: i64,
    #[arg(long)]
    pub winner: String,
    #[arg(long)]
    pub bid: f64,
    #[arg(long)]
    pub dividend: f64,
}

#[derive(Args)]
pub struct ChitIdArgs {
    pub id: String,
}

pub fn run(cmd: ChitSubCmd, format: &OutputFormat, conn: &rusqlite::Connection, out: &mut dyn std::io::Write) -> anyhow::Result<()> {
    match cmd {
        ChitSubCmd::Create(args) => {
            let fund = models::chit::ChitFund {
                id: args.id,
                entity_id: args.entity_id,
                name: args.name,
                monthly_amount: args.monthly_amount,
                total_members: args.total_members,
                total_months: args.total_months,
                start_date: args.start_date,
                end_date: None,
            };
            models::chit::create(conn, &fund)?;
            format.write_message(out, "Chit fund created")?;
        }
        ChitSubCmd::Update(args) => {
            models::chit::update(
                conn, &args.id, args.name.as_deref(), args.monthly_amount,
                args.total_members, args.total_months, args.start_date.as_deref(), args.entity_id.as_deref(),
            )?;
            format.write_message(out, "Chit fund updated")?;
        }
        ChitSubCmd::Delete(args) => {
            models::chit::delete(conn, &args.id)?;
            format.write_message(out, "Chit fund deleted")?;
        }
        ChitSubCmd::AddMember(args) => {
            models::chit::add_member(conn, &args.id, &args.name, args.contribution)?;
            format.write_message(out, "Member added")?;
        }
        ChitSubCmd::Auction(args) => {
            models::chit::record_auction(conn, &args.id, args.month, &args.winner, args.bid, args.dividend)?;
            format.write_message(out, "Auction recorded")?;
        }
        ChitSubCmd::List => {
            let chits = models::chit::list_all(conn)?;
            format.write(out, &chits)?;
        }
        ChitSubCmd::Members(args) => {
            let members = models::chit::get_members(conn, &args.id)?;
            format.write_raw_json(out, &serde_json::Value::Array(members))?;
        }
        ChitSubCmd::Auctions(args) => {
            let auctions = models::chit::get_auctions(conn, &args.id)?;
            format.write_raw_json(out, &serde_json::Value::Array(auctions))?;
        }
    }
    Ok(())
}
