use clap::{Args, Subcommand};
use crate::core::output::OutputFormat;
use crate::core::journal;
use crate::models;

#[derive(Args)]
pub struct LedgerCmd {
    #[command(subcommand)]
    pub subcommand: LedgerSubCmd,
}

#[derive(Subcommand)]
pub enum LedgerSubCmd {
    #[command(about = "Book (create, list, get)")]
    Book(BookCmd),

    #[command(about = "Account (create, list, get)")]
    Account(AccountCmd),

    #[command(about = "Create a journal entry")]
    Entry(EntryCmd),

    #[command(about = "Trial balance for a book")]
    TrialBalance(TrialBalanceArgs),

    #[command(about = "Balance sheet for a book")]
    BalanceSheet(BalanceSheetArgs),
}

#[derive(Args)]
pub struct BookCmd {
    #[command(subcommand)]
    pub subcommand: BookSubCmd,
}

#[derive(Subcommand)]
pub enum BookSubCmd {
    #[command(about = "Create a new book")]
    Create(BookCreateArgs),

    #[command(about = "List all books")]
    List,

    #[command(about = "Get book details")]
    Get(BookGetArgs),
}

#[derive(Args)]
pub struct BookCreateArgs {
    #[arg(long)]
    pub id: String,

    #[arg(long)]
    pub name: String,

    #[arg(long)]
    pub entity_id: Option<String>,

    #[arg(long, default_value = "INR")]
    pub currency: String,

    #[arg(long, default_value = "04-01")]
    pub fiscal_year_start: String,
}

#[derive(Args)]
pub struct BookGetArgs {
    pub id: String,
}

#[derive(Args)]
pub struct AccountCmd {
    #[command(subcommand)]
    pub subcommand: AccountSubCmd,
}

#[derive(Subcommand)]
pub enum AccountSubCmd {
    #[command(about = "Create a new account")]
    Create(AccountCreateArgs),

    #[command(about = "List accounts for a book")]
    List(AccountListArgs),

    #[command(about = "Get account details")]
    Get(AccountGetArgs),
}

#[derive(Args)]
pub struct AccountCreateArgs {
    #[arg(long)]
    pub id: String,

    #[arg(long = "book")]
    pub book_id: String,

    #[arg(long)]
    pub name: String,

    #[arg(long)]
    pub r#type: String,

    #[arg(long)]
    pub parent_id: Option<String>,

    #[arg(long)]
    pub meta_json: Option<String>,
}

#[derive(Args)]
pub struct AccountListArgs {
    #[arg(long = "book")]
    pub book_id: String,
}

#[derive(Args)]
pub struct AccountGetArgs {
    pub id: String,
}

#[derive(Args)]
pub struct EntryCmd {
    #[command(subcommand)]
    pub subcommand: EntrySubCmd,
}

#[derive(Subcommand)]
pub enum EntrySubCmd {
    #[command(about = "Create a journal entry")]
    Create(EntryCreateArgs),

    #[command(about = "List entries for a book")]
    List(EntryListArgs),

    #[command(about = "List cross-book references")]
    CrossBook(CrossBookListArgs),
}

#[derive(Args)]
pub struct CrossBookListArgs {
    #[arg(long)]
    pub book_id: Option<String>,
}

#[derive(Args)]
pub struct EntryCreateArgs {
    #[arg(long = "book")]
    pub book_id: String,

    #[arg(long)]
    pub date: String,

    #[arg(long)]
    pub narration: String,

    #[arg(long, value_delimiter = ',')]
    pub lines: Vec<String>,
}

#[derive(Args)]
pub struct EntryListArgs {
    #[arg(long = "book")]
    pub book_id: String,

    #[arg(long)]
    pub from: Option<String>,

    #[arg(long)]
    pub to: Option<String>,
}

#[derive(Args)]
pub struct TrialBalanceArgs {
    #[arg(long = "book")]
    pub book_id: String,
}

#[derive(Args)]
pub struct BalanceSheetArgs {
    #[arg(long = "book")]
    pub book_id: String,
}

fn parse_entry_lines(lines: &[String]) -> anyhow::Result<Vec<journal::JournalLine>> {
    let mut result = Vec::new();
    for line in lines {
        let parts: Vec<&str> = line.splitn(4, ':').collect();
        if parts.len() < 3 {
            anyhow::bail!("Invalid line format: '{}'. Expected 'account_id:d|D|c|C:amount[:tds_section]'", line);
        }
        let account_id = parts[0].to_string();
        let side_char = parts[1].trim().to_lowercase();
        let amount: f64 = parts[2].parse()?;

        let side = match side_char.as_str() {
            "d" | "debit" => journal::Side::Debit,
            "c" | "credit" => journal::Side::Credit,
            _ => anyhow::bail!("Invalid side: '{}'. Use 'd'/'debit' or 'c'/'credit'", side_char),
        };

        let tds_section = if parts.len() > 3 && !parts[3].is_empty() {
            Some(parts[3].to_string())
        } else {
            None
        };

        result.push(journal::JournalLine {
            account_id,
            amount,
            side,
            tds_section,
            linked_transaction_id: None,
        });
    }
    Ok(result)
}

pub fn run(cmd: LedgerSubCmd, format: &OutputFormat, conn: &rusqlite::Connection) -> anyhow::Result<()> {
    let mut stdout = std::io::stdout();

    match cmd {
        LedgerSubCmd::Book(book_cmd) => run_book(book_cmd.subcommand, format, conn),
        LedgerSubCmd::Account(account_cmd) => run_account(account_cmd.subcommand, format, conn),
        LedgerSubCmd::Entry(entry_cmd) => run_entry(entry_cmd.subcommand, format, conn),
        LedgerSubCmd::TrialBalance(args) => {
            let tb = journal::get_trial_balance(conn, &args.book_id)?;
            format.write(&mut stdout, &tb, None)?;
            Ok(())
        }
        LedgerSubCmd::BalanceSheet(args) => {
            let bs = journal::get_balance_sheet(conn, &args.book_id)?;
            format.write(&mut stdout, &bs, None)?;
            Ok(())
        }
    }
}

fn run_book(cmd: BookSubCmd, format: &OutputFormat, conn: &rusqlite::Connection) -> anyhow::Result<()> {
    let mut stdout = std::io::stdout();
    match cmd {
        BookSubCmd::Create(args) => {
            let book = models::book::Book {
                id: args.id,
                entity_id: args.entity_id,
                name: args.name,
                currency: args.currency,
                fiscal_year_start: args.fiscal_year_start,
                created_at: None,
            };
            models::book::create(conn, &book)?;
            format.write_message(&mut stdout, "Book created successfully")?;
        }
        BookSubCmd::List => {
            let books = models::book::list(conn)?;
            format.write(&mut stdout, &books, None)?;
        }
        BookSubCmd::Get(args) => {
            let book = models::book::get(conn, &args.id)?;
            format.write_single(&mut stdout, &book)?;
        }
    }
    Ok(())
}

fn run_account(cmd: AccountSubCmd, format: &OutputFormat, conn: &rusqlite::Connection) -> anyhow::Result<()> {
    let mut stdout = std::io::stdout();
    match cmd {
        AccountSubCmd::Create(args) => {
            let account = models::account::Account {
                id: args.id,
                book_id: args.book_id,
                name: args.name,
                account_type: args.r#type,
                parent_id: args.parent_id,
                meta_json: args.meta_json,
                created_at: None,
            };
            models::account::create(conn, &account)?;
            format.write_message(&mut stdout, "Account created successfully")?;
        }
        AccountSubCmd::List(args) => {
            let accounts = models::account::list_by_book(conn, &args.book_id)?;
            format.write(&mut stdout, &accounts, None)?;
        }
        AccountSubCmd::Get(args) => {
            let account = models::account::get(conn, &args.id)?;
            format.write_single(&mut stdout, &account)?;
        }
    }
    Ok(())
}

fn run_entry(cmd: EntrySubCmd, format: &OutputFormat, conn: &rusqlite::Connection) -> anyhow::Result<()> {
    let mut stdout = std::io::stdout();
    match cmd {
        EntrySubCmd::Create(args) => {
            let lines = parse_entry_lines(&args.lines)?;
            let entry = journal::JournalEntry {
                book_id: args.book_id,
                date: args.date,
                narration: args.narration,
                lines,
                tags: Vec::new(),
            };
            let entry_id = journal::create_entry(conn, &entry)?;
            format.write_message(&mut stdout, &format!("Entry created with id {entry_id}"))?;
        }
        EntrySubCmd::List(args) => {
            let entries = models::entry::list_by_book(
                conn,
                &args.book_id,
                args.from.as_deref(),
                args.to.as_deref(),
                Some(100),
            )?;
            format.write(&mut stdout, &entries, None)?;
        }
        EntrySubCmd::CrossBook(args) => {
            let sql = if args.book_id.is_some() {
                "SELECT id, from_book_id, to_book_id, from_entry_id, to_entry_id, amount, narration FROM cross_book_refs WHERE from_book_id = ?1 OR to_book_id = ?1"
            } else {
                "SELECT id, from_book_id, to_book_id, from_entry_id, to_entry_id, amount, narration FROM cross_book_refs"
            };
            let mut stmt = conn.prepare(sql)?;
            let rows: Vec<serde_json::Value> = if let Some(bid) = &args.book_id {
                stmt.query_map(rusqlite::params![bid], |row| Ok(serde_json::json!({
                    "id": row.get::<_, String>(0)?, "from_book": row.get::<_, String>(1)?,
                    "to_book": row.get::<_, String>(2)?, "from_entry": row.get::<_, String>(3)?,
                    "to_entry": row.get::<_, String>(4)?, "amount": row.get::<_, f64>(5)?,
                    "narration": row.get::<_, Option<String>>(6)?,
                })))?.collect::<Result<Vec<_>, _>>()?
            } else {
                stmt.query_map([], |row| Ok(serde_json::json!({
                    "id": row.get::<_, String>(0)?, "from_book": row.get::<_, String>(1)?,
                    "to_book": row.get::<_, String>(2)?, "from_entry": row.get::<_, String>(3)?,
                    "to_entry": row.get::<_, String>(4)?, "amount": row.get::<_, f64>(5)?,
                    "narration": row.get::<_, Option<String>>(6)?,
                })))?.collect::<Result<Vec<_>, _>>()?
            };
            format.write_raw_json(&mut stdout, &serde_json::Value::Array(rows))?;
        }
    }
    Ok(())
}
