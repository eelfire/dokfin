use clap::{Args, Subcommand};
use crate::core::errors::DokfinError;
use crate::core::output::OutputFormat;
use crate::models;

#[derive(Args)]
pub struct BudgetCmd {
    #[command(subcommand)]
    pub subcommand: BudgetSubCmd,
}

#[derive(Subcommand)]
pub enum BudgetSubCmd {
    #[command(about = "Create a new budget")]
    Create(BudgetCreateArgs),

    #[command(about = "Add a category to a budget")]
    Category(CategoryCmd),

    #[command(about = "Track budget vs actuals")]
    Track(BudgetTrackArgs),

    #[command(about = "List all budgets")]
    List,

    #[command(about = "Create from a pre-built template")]
    Template(BudgetTemplateArgs),

    #[command(about = "Record a contribution to a budget")]
    Contribute(BudgetContributeArgs),

    #[command(about = "List contributions for a budget")]
    Contributions(BudgetContributionsArgs),

    #[command(about = "Update budget fields")]
    Update(BudgetUpdateArgs),

    #[command(about = "Delete a budget")]
    Delete(BudgetDeleteArgs),
}

#[derive(Args)]
pub struct BudgetCreateArgs {
    #[arg(long)]
    pub id: String,

    #[arg(long)]
    pub name: String,

    #[arg(long)]
    pub period_type: String,

    #[arg(long)]
    pub total: f64,

    #[arg(long)]
    pub start_date: String,

    #[arg(long)]
    pub end_date: Option<String>,

    #[arg(long)]
    pub entity_id: Option<String>,
}

#[derive(Args)]
pub struct CategoryCmd {
    #[command(subcommand)]
    pub subcommand: CategorySubCmd,
}

#[derive(Subcommand)]
pub enum CategorySubCmd {
    #[command(about = "Add a category to a budget")]
    Add(CategoryAddArgs),
}

#[derive(Args)]
pub struct CategoryAddArgs {
    #[arg(long)]
    pub id: String,

    #[arg(long)]
    pub budget_id: String,

    #[arg(long)]
    pub name: String,

    #[arg(long)]
    pub limit: f64,
}

#[derive(Args)]
pub struct BudgetTrackArgs {
    pub budget_id: String,
}

#[derive(Args)]
pub struct BudgetContributeArgs {
    #[arg(long)]
    pub budget_id: String,
    #[arg(long)]
    pub contributor: String,
    #[arg(long)]
    pub amount: f64,
}

#[derive(Args)]
pub struct BudgetContributionsArgs {
    pub budget_id: String,
}

#[derive(Args)]
pub struct BudgetUpdateArgs {
    pub id: String,

    #[arg(long)]
    pub name: Option<String>,

    #[arg(long)]
    pub period_type: Option<String>,

    #[arg(long)]
    pub total: Option<f64>,

    #[arg(long)]
    pub start_date: Option<String>,

    #[arg(long)]
    pub end_date: Option<String>,

    #[arg(long)]
    pub entity_id: Option<String>,
}

#[derive(Args)]
pub struct BudgetDeleteArgs {
    pub id: String,
}

#[derive(Args)]
pub struct BudgetTemplateArgs {
    #[arg(long)]
    pub id: String,

    #[arg(long)]
    pub name: String,

    #[arg(long)]
    pub template: String,

    #[arg(long)]
    pub start_date: String,

    #[arg(long)]
    pub entity_id: Option<String>,

    #[arg(long, default_value = "0")]
    pub guests: i64,
}

const DIWALI_TEMPLATE: &[(&str, f64)] = &[
    ("Sweets + Dry fruits", 12000.0),
    ("New Clothes", 25000.0),
    ("Decoration + Lights", 8000.0),
    ("Firecrackers", 5000.0),
    ("Gifts for relatives", 15000.0),
    ("Gifts for kids (cash)", 30000.0),
    ("Puja samagri", 5000.0),
];

const MONTHLY_HOUSEHOLD: &[(&str, f64)] = &[
    ("Grocery (kirana)", 20000.0),
    ("Dairy (milk, curd, ghee)", 4000.0),
    ("Vegetables + fruits", 3000.0),
    ("Maid salary", 6000.0),
    ("Electricity", 4000.0),
    ("Gas cylinder", 2200.0),
    ("Internet + cable", 1500.0),
    ("Medicines", 2000.0),
    ("Miscellaneous", 7300.0),
];

const WEDDING_TEMPLATE: &[(&str, f64)] = &[
    ("Mandap + Decoration", 150000.0),
    ("Catering (per guest ~500)", 250000.0),
    ("Mehendi function", 35000.0),
    ("Sangeet function", 75000.0),
    ("Pithi ceremony", 20000.0),
    ("Barat expenses", 100000.0),
    ("Reception", 200000.0),
    ("Bridal jewellery", 300000.0),
    ("Groom jewellery", 100000.0),
    ("Bridal clothes", 100000.0),
    ("Family clothes", 150000.0),
    ("Photography + Videography", 80000.0),
    ("Invitation cards", 25000.0),
    ("Transportation", 40000.0),
    ("Misc gifts", 75000.0),
];

pub fn run(cmd: BudgetSubCmd, format: &OutputFormat, conn: &rusqlite::Connection, out: &mut dyn std::io::Write) -> anyhow::Result<()> {

    match cmd {
        BudgetSubCmd::Create(args) => {
            use rusqlite::params;
            conn.execute(
                "INSERT INTO budgets (id, entity_id, name, period_type, total_limit, start_date, end_date) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![args.id, args.entity_id, args.name, args.period_type, args.total, args.start_date, args.end_date],
            )?;
            format.write_message(out, "Budget created successfully")?;
        }
        BudgetSubCmd::Category(c) => run_category(c.subcommand, format, conn, out)?,
        BudgetSubCmd::Track(args) => {
            let track = models::budget::track_budget(conn, &args.budget_id)?;
            format.write_raw_json(out, &serde_json::Value::Array(track))?;
        }
        BudgetSubCmd::List => {
            let budgets = models::budget::list_all(conn)?;
            format.write(out, &budgets)?;
        }
        BudgetSubCmd::Template(args) => {
            use rusqlite::params;
            let template_data: &[(&str, f64)] = match args.template.as_str() {
                "diwali" => DIWALI_TEMPLATE,
                "wedding-gujarati" | "wedding" => WEDDING_TEMPLATE,
                "monthly-household" | "household" => MONTHLY_HOUSEHOLD,
                _ => return Err(anyhow::anyhow!("Unknown template: {}. Available: diwali, wedding-gujarati, monthly-household", args.template)),
            };

            let total: f64 = template_data.iter().map(|(_, l)| l).sum();

            conn.execute(
                "INSERT INTO budgets (id, entity_id, name, period_type, total_limit, start_date, template) \
                 VALUES (?1, ?2, ?3, 'event', ?4, ?5, ?6)",
                params![args.id, args.entity_id, args.name, total, args.start_date, args.template],
            )?;

            for (i, (name, limit)) in template_data.iter().enumerate() {
                let cat_id = format!("bcat-{}-{}", args.id, i);
                let adjusted_limit = if args.template == "wedding-gujarati" && *name == "Catering (per guest ~500)" && args.guests > 0 {
                    500.0 * args.guests as f64
                } else {
                    *limit
                };
                conn.execute(
                    "INSERT INTO budget_categories (id, budget_id, name, category_limit) VALUES (?1, ?2, ?3, ?4)",
                    params![cat_id, args.id, name, adjusted_limit],
                )?;
            }

            format.write_message(out, &format!("Budget template '{}' created with {} categories", args.template, template_data.len()))?;
        }
        BudgetSubCmd::Contribute(args) => {
            use rusqlite::params;
            conn.execute("INSERT INTO budget_contributions (budget_id, contributor, amount) VALUES (?1, ?2, ?3)",
                params![args.budget_id, args.contributor, args.amount])?;
            format.write_message(out, "Contribution recorded")?;
        }
        BudgetSubCmd::Contributions(args) => {
            let mut stmt = conn.prepare(
                "SELECT id, budget_id, contributor, amount, created_at FROM budget_contributions WHERE budget_id = ?1 ORDER BY created_at"
            )?;
            let rows = stmt.query_map(rusqlite::params![args.budget_id], |row| {
                Ok(serde_json::json!({
                    "id": row.get::<_, i64>(0)?,
                    "budget_id": row.get::<_, String>(1)?,
                    "contributor": row.get::<_, String>(2)?,
                    "amount": row.get::<_, f64>(3)?,
                    "created_at": row.get::<_, Option<String>>(4)?,
                }))
            })?;
            let result: Vec<serde_json::Value> = rows.collect::<Result<Vec<_>, _>>()?;
            format.write_raw_json(out, &serde_json::Value::Array(result))?;
        }
        BudgetSubCmd::Update(args) => {
            use rusqlite::params;
            let updated = conn.execute(
                "UPDATE budgets SET \
                 name = COALESCE(?1, name), \
                 period_type = COALESCE(?2, period_type), \
                 total_limit = COALESCE(?3, total_limit), \
                 start_date = COALESCE(?4, start_date), \
                 end_date = COALESCE(?5, end_date), \
                 entity_id = COALESCE(?6, entity_id) \
                 WHERE id = ?7 AND archived_at IS NULL",
                params![args.name, args.period_type, args.total, args.start_date, args.end_date, args.entity_id, args.id],
            )?;
            if updated == 0 {
                return Err(DokfinError::NotFound(format!("Budget '{}' not found", args.id)).into());
            }
            format.write_message(out, "Budget updated successfully")?;
        }
        BudgetSubCmd::Delete(args) => {
            use rusqlite::params;
            let updated = conn.execute(
                "UPDATE budgets SET archived_at = datetime('now') WHERE id = ?1 AND archived_at IS NULL",
                params![args.id],
            )?;
            if updated == 0 {
                return Err(DokfinError::NotFound(format!("Budget '{}' not found", args.id)).into());
            }
            format.write_message(out, "Budget deleted successfully")?;
        }
    }
    Ok(())
}

fn run_category(cmd: CategorySubCmd, format: &OutputFormat, conn: &rusqlite::Connection, out: &mut dyn std::io::Write) -> anyhow::Result<()> {
    match cmd {
        CategorySubCmd::Add(args) => {
            use rusqlite::params;
            conn.execute(
                "INSERT INTO budget_categories (id, budget_id, name, category_limit) VALUES (?1, ?2, ?3, ?4)",
                params![args.id, args.budget_id, args.name, args.limit],
            )?;
            format.write_message(out, "Category added")?;
        }
    }
    Ok(())
}
