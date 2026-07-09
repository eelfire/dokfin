use clap::{Args, Subcommand};
use crate::core::output::OutputFormat;
use crate::models;

// ponytail: nanosecond timestamp instead of a uuid dependency — only needs to be unlikely to collide, not globally unique
fn short_id() -> String {
    format!("{:x}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos() as u32)
}

#[derive(Args)]
pub struct PortfolioCmd {
    #[command(subcommand)]
    pub subcommand: PortfolioSubCmd,
}

#[derive(Subcommand)]
pub enum PortfolioSubCmd {
    #[command(about = "Manage investment holdings")]
    Holding(HoldingCmd),

    #[command(about = "Manage F&O positions")]
    Fno(FnoCmd),

    #[command(about = "Manage gold holdings")]
    Gold(GoldCmd),

    #[command(about = "Manage ESOP grants")]
    Esop(EsopCmd),

    #[command(about = "Manage PPF accounts")]
    Ppf(PpfCmd),

    #[command(about = "Corporate actions (bonus, split, dividend)")]
    Corporate(CorporateCmd),

    #[command(about = "Asset pledges as collateral")]
    Pledge(PledgeCmd),
}

#[derive(Args)]
pub struct HoldingCmd {
    #[command(subcommand)]
    pub subcommand: HoldingSubCmd,
}

#[derive(Subcommand)]
pub enum HoldingSubCmd {
    #[command(about = "Add a new holding")]
    Add(HoldingAddArgs),

    #[command(about = "List holdings")]
    List(HoldingListArgs),

    #[command(about = "Get holding details")]
    Get(HoldingGetArgs),

    #[command(about = "Update a holding")]
    Update(HoldingUpdateArgs),

    #[command(about = "Delete a holding")]
    Delete(HoldingDeleteArgs),
}

#[derive(Args, Default)]
pub struct HoldingAddArgs {
    #[arg(long)]
    pub id: String,

    #[arg(long)]
    pub name: String,

    #[arg(long)]
    pub r#type: String,

    #[arg(long)]
    pub entity_id: Option<String>,

    #[arg(long)]
    pub symbol: Option<String>,

    #[arg(long)]
    pub quantity: Option<f64>,

    #[arg(long)]
    pub avg_price: Option<f64>,

    #[arg(long)]
    pub buy_date: Option<String>,

    #[arg(long)]
    pub broker: Option<String>,

    #[arg(long)]
    pub owner_entity_id: Option<String>,

    #[arg(long, default_value = "sole")]
    pub ownership_type: String,

    #[arg(long)]
    pub goal_id: Option<String>,
}

#[derive(Args)]
pub struct HoldingListArgs {
    #[arg(long)]
    pub entity: Option<String>,

    #[arg(long)]
    pub r#type: Option<String>,
}

#[derive(Args)]
pub struct HoldingGetArgs {
    pub id: String,
}

#[derive(Args)]
pub struct HoldingUpdateArgs {
    pub id: String,

    #[arg(long)]
    pub name: Option<String>,

    #[arg(long)]
    pub r#type: Option<String>,

    #[arg(long)]
    pub entity_id: Option<String>,

    #[arg(long)]
    pub symbol: Option<String>,

    #[arg(long)]
    pub quantity: Option<f64>,

    #[arg(long)]
    pub avg_price: Option<f64>,

    #[arg(long)]
    pub buy_date: Option<String>,

    #[arg(long)]
    pub broker: Option<String>,
}

#[derive(Args)]
pub struct HoldingDeleteArgs {
    pub id: String,
}

#[derive(Args)]
pub struct FnoCmd {
    #[command(subcommand)]
    pub subcommand: FnoSubCmd,
}

#[derive(Subcommand)]
pub enum FnoSubCmd {
    #[command(about = "List active F&O positions")]
    List(FnoListArgs),

    #[command(about = "Exit an F&O position")]
    Exit(FnoExitArgs),

    #[command(about = "Rollover F&O position to next expiry")]
    Rollover(FnoRolloverArgs),
}

#[derive(Args)]
pub struct FnoListArgs {
    #[arg(long)]
    pub entity: String,
}

#[derive(Args)]
pub struct FnoExitArgs {
    pub id: String,

    #[arg(long)]
    pub exit_price: f64,
}

#[derive(Args)]
pub struct FnoRolloverArgs {
    pub id: String,

    #[arg(long)]
    pub to_expiry: String,

    #[arg(long)]
    pub roll_spread: f64,
}

#[derive(Args)]
pub struct GoldCmd {
    #[command(subcommand)]
    pub subcommand: GoldSubCmd,
}

#[derive(Subcommand)]
pub enum GoldSubCmd {
    #[command(about = "List gold holdings")]
    List(GoldListArgs),
}

#[derive(Args)]
pub struct GoldListArgs {
    #[arg(long)]
    pub owner: Option<String>,
}

#[derive(Args)]
pub struct EsopCmd {
    #[command(subcommand)]
    pub subcommand: EsopSubCmd,
}

#[derive(Subcommand)]
pub enum EsopSubCmd {
    #[command(about = "List ESOP grants")]
    List(EsopListArgs),

    #[command(about = "Update ESOP FMV")]
    Update(EsopUpdateArgs),

    #[command(about = "Calculate exercise tax + cost")]
    Whatif(EsopWhatifArgs),
}

#[derive(Args, Default)]
pub struct EsopListArgs {
    #[arg(long)]
    pub entity: Option<String>,
}

#[derive(Args)]
pub struct EsopUpdateArgs {
    pub id: String,

    #[arg(long)]
    pub fmv: f64,
}

#[derive(Args)]
pub struct EsopWhatifArgs {
    pub id: String,

    #[arg(long)]
    pub shares: i64,
}

#[derive(Args)]
pub struct PpfCmd {
    #[command(subcommand)]
    pub subcommand: PpfSubCmd,
}

#[derive(Subcommand)]
pub enum PpfSubCmd {
    #[command(about = "List PPF accounts")]
    List,

    #[command(about = "Show PPF account details")]
    Get(PpfGetArgs),

    #[command(about = "Create a PPF account")]
    Create(PpfCreateArgs),

    #[command(about = "Extend a PPF account (with/without contribution)")]
    Extend(PpfExtendArgs),

    #[command(about = "Contribute to a PPF account")]
    Contribute(PpfContributeArgs),
}

#[derive(Args)]
pub struct PpfGetArgs {
    pub id: String,
}

#[derive(Args)]
pub struct CorporateCmd {
    #[command(subcommand)]
    pub subcommand: CorporateSubCmd,
}

#[derive(Subcommand)]
pub enum CorporateSubCmd {
    #[command(about = "List corporate actions")]
    List,
    #[command(about = "Apply a corporate action")]
    Apply(CorporateApplyArgs),
}

#[derive(Args)]
pub struct CorporateApplyArgs {
    pub id: String,
}

#[derive(Args)]
pub struct PledgeCmd {
    #[command(subcommand)]
    pub subcommand: PledgeSubCmd,
}

#[derive(Subcommand)]
pub enum PledgeSubCmd {
    #[command(about = "List asset pledges")]
    List,
    #[command(about = "Pledge an asset as collateral")]
    Add(PledgeAddArgs),
    #[command(about = "Release a pledge")]
    Release(PledgeIdArgs),
}

#[derive(Args)]
pub struct PledgeAddArgs {
    #[arg(long)]
    pub loan_id: String,
    #[arg(long = "asset-type")]
    pub asset_type: String,
    #[arg(long = "asset-id")]
    pub asset_id: String,
    #[arg(long)]
    pub description: String,
}

#[derive(Args)]
pub struct PledgeIdArgs {
    pub id: String,
}

#[derive(Args)]
pub struct PpfCreateArgs {
    #[arg(long)]
    pub id: String,
    #[arg(long = "entity")]
    pub entity_id: Option<String>,
    #[arg(long = "account-no")]
    pub account_no: String,
    #[arg(long = "bank")]
    pub bank_post_office: String,
    #[arg(long = "opened")]
    pub opened_date: String,
    #[arg(long = "maturity")]
    pub maturity_date: String,
    #[arg(long, default_value = "0")]
    pub current_balance: f64,
    #[arg(long)]
    pub annual_contribution: Option<f64>,
}

#[derive(Args)]
pub struct PpfExtendArgs {
    pub id: String,
    #[arg(long)]
    pub extension_type: String,
}

#[derive(Args)]
pub struct PpfContributeArgs {
    pub id: String,
    #[arg(long)]
    pub amount: f64,
}

pub fn run(cmd: PortfolioSubCmd, format: &OutputFormat, conn: &rusqlite::Connection, out: &mut dyn std::io::Write) -> anyhow::Result<()> {
    match cmd {
        PortfolioSubCmd::Holding(h) => run_holding(h.subcommand, format, conn, out),
        PortfolioSubCmd::Fno(f) => run_fno(f.subcommand, format, conn, out),
        PortfolioSubCmd::Gold(g) => run_gold(g.subcommand, format, conn, out),
        PortfolioSubCmd::Esop(e) => run_esop(e.subcommand, format, conn, out),
        PortfolioSubCmd::Ppf(p) => run_ppf(p.subcommand, format, conn, out),
        PortfolioSubCmd::Corporate(c) => run_corporate(c.subcommand, format, conn, out),
        PortfolioSubCmd::Pledge(p) => run_pledge(p.subcommand, format, conn, out),
    }
}

fn run_holding(cmd: HoldingSubCmd, format: &OutputFormat, conn: &rusqlite::Connection, out: &mut dyn std::io::Write) -> anyhow::Result<()> {
    match cmd {
        HoldingSubCmd::Add(args) => {
            let holding = models::holding::Holding {
                id: args.id,
                entity_id: args.entity_id,
                holding_type: args.r#type,
                symbol: args.symbol,
                name: args.name,
                quantity: args.quantity,
                avg_price: args.avg_price,
                buy_date: args.buy_date,
                broker: args.broker,
                owner_entity_id: args.owner_entity_id,
                ownership_type: args.ownership_type,
                joint_owners_json: None,
                goal_id: args.goal_id,
                created_at: None,
            };
            models::holding::create(conn, &holding)?;
            format.write_message(out, "Holding created successfully")?;
        }
        HoldingSubCmd::List(args) => {
            let holdings = if let Some(entity) = args.entity {
                models::holding::list_by_entity(conn, &entity)?
            } else {
                models::holding::list_all(conn)?
            };
            format.write(out, &holdings)?;
        }
        HoldingSubCmd::Get(args) => {
            let holding = models::holding::get(conn, &args.id)?;
            format.write_single(out, &holding)?;
        }
        HoldingSubCmd::Update(args) => {
            models::holding::update(
                conn, &args.id, args.name.as_deref(), args.r#type.as_deref(), args.entity_id.as_deref(),
                args.symbol.as_deref(), args.quantity, args.avg_price, args.buy_date.as_deref(), args.broker.as_deref(),
            )?;
            format.write_message(out, "Holding updated successfully")?;
        }
        HoldingSubCmd::Delete(args) => {
            models::holding::delete(conn, &args.id)?;
            format.write_message(out, "Holding deleted successfully")?;
        }
    }
    Ok(())
}

fn run_fno(cmd: FnoSubCmd, format: &OutputFormat, conn: &rusqlite::Connection, out: &mut dyn std::io::Write) -> anyhow::Result<()> {
    use rusqlite::params;

    match cmd {
        FnoSubCmd::List(args) => {
            let positions = models::fno::list_active(conn, &args.entity)?;
            format.write(out, &positions)?;
        }
        FnoSubCmd::Exit(args) => {
            models::fno::exit_position(conn, &args.id, args.exit_price)?;
            format.write_message(out, "F&O position exited")?;
        }
        FnoSubCmd::Rollover(args) => {
            let positions = models::fno::list_all(conn)?;
            let pos = positions.iter().find(|p| p.id == args.id)
                .ok_or_else(|| anyhow::anyhow!("F&O position '{}' not found", args.id))?;

            let roll_id = format!("{}-rolled", args.id);
            let existing_count: i64 = conn.query_row(
                "SELECT COUNT(*) FROM fno_positions WHERE id = ?1", params![roll_id], |r| r.get(0)
            )?;
            let new_id = if existing_count > 0 {
                format!("{}-{}", roll_id, short_id())
            } else { roll_id };

            conn.execute(
                "INSERT INTO fno_positions (id, entity_id, symbol, instrument, strike, expiry, quantity, buy_price, buy_date, current_price, status) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, date('now'), ?8, 'active')",
                params![new_id, pos.entity_id, pos.symbol, pos.instrument, pos.strike, args.to_expiry, pos.quantity, pos.buy_price.unwrap_or(0.0) + args.roll_spread],
            )?;

            conn.execute(
                "UPDATE fno_positions SET status = 'exited', current_price = ?1 WHERE id = ?2",
                params![pos.buy_price.unwrap_or(0.0) + args.roll_spread, args.id],
            )?;

            let result = serde_json::json!({
                "rolled_from": args.id,
                "new_position_id": new_id,
                "symbol": pos.symbol,
                "quantity": pos.quantity,
                "new_expiry": args.to_expiry,
                "roll_cost": args.roll_spread * pos.quantity as f64,
            });
            format.write_raw_json(out, &result)?;
        }
    }
    Ok(())
}

fn run_gold(cmd: GoldSubCmd, format: &OutputFormat, conn: &rusqlite::Connection, out: &mut dyn std::io::Write) -> anyhow::Result<()> {
    match cmd {
        GoldSubCmd::List(args) => {
            let gold_holdings = if let Some(owner) = args.owner {
                models::gold::list_by_owner(conn, &owner)?
            } else {
                models::gold::list_all(conn)?
            };
            format.write(out, &gold_holdings)?;
        }
    }
    Ok(())
}

fn run_esop(cmd: EsopSubCmd, format: &OutputFormat, conn: &rusqlite::Connection, out: &mut dyn std::io::Write) -> anyhow::Result<()> {
    use rusqlite::params;

    match cmd {
        EsopSubCmd::List(args) => {
            let mut sql = String::from(
                "SELECT id, entity_id, company_name, total_shares, vested_shares, exercised_shares, \
                 strike_price, fmv, grant_date, vesting_start, status FROM esop_grants"
            );
            if args.entity.is_some() {
                sql.push_str(" WHERE entity_id = ?1");
            }
            let mut stmt = conn.prepare(&sql)?;
            let results: Vec<serde_json::Value> = if let Some(ref eid) = args.entity {
                stmt.query_map(params![eid], esop_row_mapper)?
                    .collect::<Result<Vec<_>, _>>()?
            } else {
                stmt.query_map([], esop_row_mapper)?
                    .collect::<Result<Vec<_>, _>>()?
            };
            format.write_raw_json(out, &serde_json::Value::Array(results))?;
        }
        EsopSubCmd::Update(args) => {
            conn.execute(
                "UPDATE esop_grants SET fmv = ?1 WHERE id = ?2",
                params![args.fmv, args.id],
            )?;
            format.write_message(out, "ESOP FMV updated")?;
        }
        EsopSubCmd::Whatif(args) => {
            let grant = conn.query_row(
                "SELECT strike_price, fmv FROM esop_grants WHERE id = ?1",
                params![args.id],
                |row| Ok((row.get::<_, f64>(0)?, row.get::<_, f64>(1)?)),
            )?;

            let strike = grant.0;
            let fmv = grant.1;
            let exercise_cost = strike * args.shares as f64;
            let perquisite = (fmv - strike) * args.shares as f64;
            let tax = perquisite * 0.312; // ~31.2% marginal tax

            let result = serde_json::json!({
                "shares": args.shares,
                "strike_price": strike,
                "fmv": fmv,
                "exercise_cost": exercise_cost,
                "perquisite_taxable": perquisite,
                "estimated_tax": (tax * 100.0).round() / 100.0,
                "total_outflow": (exercise_cost + tax * 100.0).round() / 100.0,
            });
            format.write_raw_json(out, &result)?;
        }
    }
    Ok(())
}

fn run_ppf(cmd: PpfSubCmd, format: &OutputFormat, conn: &rusqlite::Connection, out: &mut dyn std::io::Write) -> anyhow::Result<()> {
    match cmd {
        PpfSubCmd::List => {
            let ppfs = models::ppf::list_all(conn)?;
            format.write(out, &ppfs)?;
        }
        PpfSubCmd::Get(args) => {
            let ppfs = models::ppf::list_all(conn)?;
            let ppf = ppfs.iter().find(|p| p.id == args.id)
                .ok_or_else(|| anyhow::anyhow!("PPF '{}' not found", args.id))?;
            format.write_single(out, ppf)?;
        }
        PpfSubCmd::Create(args) => {
            models::ppf::create(conn, &models::ppf::PpfAccount {
                id: args.id, entity_id: args.entity_id, account_no: args.account_no,
                bank_post_office: args.bank_post_office, opened_date: args.opened_date,
                maturity_date: args.maturity_date, extended_count: 0, extension_type: Some("none".to_string()),
                current_balance: args.current_balance, annual_contribution: args.annual_contribution,
            })?;
            format.write_message(out, "PPF account created")?;
        }
        PpfSubCmd::Extend(args) => {
            models::ppf::extend(conn, &args.id, &args.extension_type)?;
            format.write_message(out, &format!("PPF {} extended ({})", args.id, args.extension_type))?;
        }
        PpfSubCmd::Contribute(args) => {
            models::ppf::contribute(conn, &args.id, args.amount)?;
            format.write_message(out, &format!("Contributed ₹{} to PPF {}", args.amount, args.id))?;
        }
    }
    Ok(())
}

fn run_corporate(cmd: CorporateSubCmd, format: &OutputFormat, conn: &rusqlite::Connection, out: &mut dyn std::io::Write) -> anyhow::Result<()> {
    match cmd {
        CorporateSubCmd::List => {
            let actions = models::corporate::list_all(conn)?;
            format.write(out, &actions)?;
        }
        CorporateSubCmd::Apply(args) => {
            let msg = models::corporate::apply(conn, &args.id)?;
            format.write_message(out, &msg)?;
        }
    }
    Ok(())
}

fn run_pledge(cmd: PledgeSubCmd, format: &OutputFormat, conn: &rusqlite::Connection, out: &mut dyn std::io::Write) -> anyhow::Result<()> {
    match cmd {
        PledgeSubCmd::List => {
            let mut stmt = conn.prepare("SELECT id, loan_id, asset_type, asset_id, description, status FROM asset_pledges ORDER BY id")?;
            let rows = stmt.query_map([], |row| Ok(serde_json::json!({
                "id": row.get::<_, String>(0)?, "loan_id": row.get::<_, String>(1)?,
                "asset_type": row.get::<_, String>(2)?, "asset_id": row.get::<_, String>(3)?,
                "description": row.get::<_, String>(4)?, "status": row.get::<_, String>(5)?,
            })))?;
            let result: Vec<serde_json::Value> = rows.collect::<Result<Vec<_>, _>>()?;
            format.write_raw_json(out, &serde_json::Value::Array(result))?;
        }
        PledgeSubCmd::Add(args) => {
            let id = format!("pledge-{}", short_id());
            conn.execute("INSERT INTO asset_pledges (id, loan_id, asset_type, asset_id, description, status) VALUES (?1,?2,?3,?4,?5,'active')",
                rusqlite::params![id, args.loan_id, args.asset_type, args.asset_id, args.description])?;
            format.write_message(out, &format!("Pledge {} created", id))?;
        }
        PledgeSubCmd::Release(args) => {
            conn.execute("UPDATE asset_pledges SET status = 'released' WHERE id = ?1", rusqlite::params![&args.id])?;
            format.write_message(out, &format!("Pledge {} released", args.id))?;
        }
    }
    Ok(())
}

fn esop_row_mapper(row: &rusqlite::Row) -> rusqlite::Result<serde_json::Value> {
    Ok(serde_json::json!({
        "id": row.get::<_, String>(0)?,
        "entity_id": row.get::<_, Option<String>>(1)?,
        "company": row.get::<_, String>(2)?,
        "total_shares": row.get::<_, i64>(3)?,
        "vested_shares": row.get::<_, i64>(4)?,
        "exercised_shares": row.get::<_, i64>(5)?,
        "strike_price": row.get::<_, f64>(6)?,
        "fmv": row.get::<_, f64>(7)?,
        "grant_date": row.get::<_, String>(8)?,
        "vesting_start": row.get::<_, String>(9)?,
        "status": row.get::<_, String>(10)?,
    }))
}
