use clap::{Args, Subcommand};
use crate::core::output::OutputFormat;
use crate::models;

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
}

#[derive(Args)]
pub struct PpfGetArgs {
    pub id: String,
}

pub fn run(cmd: PortfolioSubCmd, format: &OutputFormat, conn: &rusqlite::Connection) -> anyhow::Result<()> {
    match cmd {
        PortfolioSubCmd::Holding(h) => run_holding(h.subcommand, format, conn),
        PortfolioSubCmd::Fno(f) => run_fno(f.subcommand, format, conn),
        PortfolioSubCmd::Gold(g) => run_gold(g.subcommand, format, conn),
        PortfolioSubCmd::Esop(e) => run_esop(e.subcommand, format, conn),
        PortfolioSubCmd::Ppf(p) => run_ppf(p.subcommand, format, conn),
    }
}

fn run_holding(cmd: HoldingSubCmd, format: &OutputFormat, conn: &rusqlite::Connection) -> anyhow::Result<()> {
    let mut stdout = std::io::stdout();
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
            format.write_message(&mut stdout, "Holding created successfully")?;
        }
        HoldingSubCmd::List(args) => {
            let holdings = if let Some(entity) = args.entity {
                models::holding::list_by_entity(conn, &entity)?
            } else {
                models::holding::list_all(conn)?
            };
            format.write(&mut stdout, &holdings, None)?;
        }
        HoldingSubCmd::Get(args) => {
            let holding = models::holding::get(conn, &args.id)?;
            format.write_single(&mut stdout, &holding)?;
        }
    }
    Ok(())
}

fn run_fno(cmd: FnoSubCmd, format: &OutputFormat, conn: &rusqlite::Connection) -> anyhow::Result<()> {
    let mut stdout = std::io::stdout();
    use rusqlite::params;

    match cmd {
        FnoSubCmd::List(args) => {
            let positions = models::fno::list_active(conn, &args.entity)?;
            format.write(&mut stdout, &positions, None)?;
        }
        FnoSubCmd::Exit(args) => {
            models::fno::exit_position(conn, &args.id, args.exit_price)?;
            format.write_message(&mut stdout, "F&O position exited")?;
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
                format!("{}-{}", roll_id, uuid::Uuid::new_v4().to_string().split('-').next().unwrap())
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
            format.write_raw_json(&mut stdout, &result)?;
        }
    }
    Ok(())
}

fn run_gold(cmd: GoldSubCmd, format: &OutputFormat, conn: &rusqlite::Connection) -> anyhow::Result<()> {
    let mut stdout = std::io::stdout();
    match cmd {
        GoldSubCmd::List(args) => {
            let gold_holdings = if let Some(owner) = args.owner {
                models::gold::list_by_owner(conn, &owner)?
            } else {
                models::gold::list_all(conn)?
            };
            format.write(&mut stdout, &gold_holdings, None)?;
        }
    }
    Ok(())
}

fn run_esop(cmd: EsopSubCmd, format: &OutputFormat, conn: &rusqlite::Connection) -> anyhow::Result<()> {
    let mut stdout = std::io::stdout();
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
            format.write_raw_json(&mut stdout, &serde_json::Value::Array(results))?;
        }
        EsopSubCmd::Update(args) => {
            conn.execute(
                "UPDATE esop_grants SET fmv = ?1 WHERE id = ?2",
                params![args.fmv, args.id],
            )?;
            format.write_message(&mut stdout, "ESOP FMV updated")?;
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
            format.write_raw_json(&mut stdout, &result)?;
        }
    }
    Ok(())
}

fn run_ppf(cmd: PpfSubCmd, format: &OutputFormat, conn: &rusqlite::Connection) -> anyhow::Result<()> {
    let mut stdout = std::io::stdout();
    match cmd {
        PpfSubCmd::List => {
            let ppfs = models::ppf::list_all(conn)?;
            format.write(&mut stdout, &ppfs, None)?;
        }
        PpfSubCmd::Get(args) => {
            let ppfs = models::ppf::list_all(conn)?;
            let ppf = ppfs.iter().find(|p| p.id == args.id)
                .ok_or_else(|| anyhow::anyhow!("PPF '{}' not found", args.id))?;
            format.write_single(&mut stdout, ppf)?;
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
