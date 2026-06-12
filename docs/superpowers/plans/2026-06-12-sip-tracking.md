# SIP/STP Tracking Implementation Plan

> **For agentic workers:** Use subagent-driven-development or executing-plans. Steps use checkbox (`- [ ]`) syntax.

**Goal:** SIP configuration, calendar, recording, and NAV tracking for mutual funds.

**Architecture:** Two new tables (`sip_configs`, `nav_history`). SIP model + CLI. `record` updates holding quantity/avg_price. `calendar` shows upcoming SIP dates.

**Tech Stack:** Rust, rusqlite, serde_json, clap, chrono.

---

### Task 1: Add tables to migration

**Files:**
- Modify: `migrations/001_initial.sql`

Append:

```sql
CREATE TABLE IF NOT EXISTS sip_configs (
    id TEXT PRIMARY KEY,
    holding_id TEXT NOT NULL REFERENCES holdings(id),
    amount REAL NOT NULL,
    frequency TEXT NOT NULL CHECK(frequency IN ('monthly','quarterly')),
    sip_date INTEGER NOT NULL,
    start_date TEXT NOT NULL,
    end_date TEXT,
    status TEXT DEFAULT 'active' CHECK(status IN ('active','paused','completed','cancelled')),
    created_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS nav_history (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    holding_id TEXT NOT NULL REFERENCES holdings(id),
    date TEXT NOT NULL,
    nav REAL NOT NULL,
    UNIQUE(holding_id, date)
);
```

- [ ] Verify: `cargo test --test integration test_config_init` → PASS
- [ ] Commit: `git add migrations/001_initial.sql && git commit -m "feat(sip): add sip_configs and nav_history tables"`

---

### Task 2: Create SIP model

**Files:**
- Create: `src/models/sip.rs`
- Modify: `src/models/mod.rs`

```rust
use rusqlite::{Connection, params};
use serde::Serialize;
use anyhow::Context;
use crate::core::errors::DokfinError;

#[derive(Debug, Serialize)]
pub struct SipConfig {
    pub id: String,
    pub holding_id: String,
    pub amount: f64,
    pub frequency: String,
    pub sip_date: i64,
    pub start_date: String,
    pub end_date: Option<String>,
    pub status: String,
    pub created_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct SipCalendarEntry {
    pub sip_id: String,
    pub holding_id: String,
    pub holding_name: String,
    pub amount: f64,
    pub frequency: String,
    pub next_date: String,
}

pub fn create(conn: &Connection, sip: &SipConfig) -> anyhow::Result<()> {
    let exists: bool = conn
        .query_row("SELECT COUNT(*) > 0 FROM sip_configs WHERE id = ?1", params![sip.id], |row| row.get(0))
        .unwrap_or(false);
    if exists {
        return Err(DokfinError::AlreadyExists(format!("SIP '{}' already exists", sip.id)).into());
    }
    conn.execute(
        "INSERT INTO sip_configs (id, holding_id, amount, frequency, sip_date, start_date, end_date, status) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![sip.id, sip.holding_id, sip.amount, sip.frequency, sip.sip_date, sip.start_date, sip.end_date, sip.status],
    ).context("Failed to create SIP")?;
    Ok(())
}

pub fn get(conn: &Connection, id: &str) -> anyhow::Result<SipConfig> {
    conn.query_row(
        "SELECT id, holding_id, amount, frequency, sip_date, start_date, end_date, status, created_at \
         FROM sip_configs WHERE id = ?1",
        params![id],
        |row| Ok(SipConfig {
            id: row.get(0)?, holding_id: row.get(1)?, amount: row.get(2)?,
            frequency: row.get(3)?, sip_date: row.get(4)?, start_date: row.get(5)?,
            end_date: row.get(6)?, status: row.get(7)?, created_at: row.get(8)?,
        }),
    ).map_err(|_| DokfinError::NotFound(format!("SIP '{id}' not found")).into())
}

pub fn list_all(conn: &Connection) -> anyhow::Result<Vec<SipConfig>> {
    let mut stmt = conn.prepare(
        "SELECT id, holding_id, amount, frequency, sip_date, start_date, end_date, status, created_at \
         FROM sip_configs ORDER BY status, start_date DESC"
    )?;
    Ok(stmt.query_map([], |row| Ok(SipConfig {
        id: row.get(0)?, holding_id: row.get(1)?, amount: row.get(2)?,
        frequency: row.get(3)?, sip_date: row.get(4)?, start_date: row.get(5)?,
        end_date: row.get(6)?, status: row.get(7)?, created_at: row.get(8)?,
    }))?.collect::<Result<Vec<_>, _>>()?)
}

pub fn list_by_status(conn: &Connection, status: &str) -> anyhow::Result<Vec<SipConfig>> {
    let mut stmt = conn.prepare(
        "SELECT id, holding_id, amount, frequency, sip_date, start_date, end_date, status, created_at \
         FROM sip_configs WHERE status = ?1 ORDER BY start_date DESC"
    )?;
    Ok(stmt.query_map(params![status], |row| Ok(SipConfig {
        id: row.get(0)?, holding_id: row.get(1)?, amount: row.get(2)?,
        frequency: row.get(3)?, sip_date: row.get(4)?, start_date: row.get(5)?,
        end_date: row.get(6)?, status: row.get(7)?, created_at: row.get(8)?,
    }))?.collect::<Result<Vec<_>, _>>()?)
}

pub fn delete(conn: &Connection, id: &str) -> anyhow::Result<()> {
    let deleted = conn.execute("DELETE FROM sip_configs WHERE id = ?1", params![id])
        .context("Failed to delete SIP")?;
    if deleted == 0 {
        return Err(DokfinError::NotFound(format!("SIP '{id}' not found")).into());
    }
    Ok(())
}

pub fn get_calendar(conn: &Connection, year: i32, month: u32) -> anyhow::Result<Vec<SipCalendarEntry>> {
    let start_date = format!("{}-{:02}-01", year, month);
    let next_month = if month == 12 { (year + 1, 1) } else { (year, month + 1) };
    let end_date = format!("{}-{:02}-01", next_month.0, next_month.1);

    let mut stmt = conn.prepare(
        "SELECT sc.id, sc.holding_id, h.name, sc.amount, sc.frequency, sc.sip_date, sc.start_date, sc.end_date
         FROM sip_configs sc
         JOIN holdings h ON h.id = sc.holding_id
         WHERE sc.status = 'active'
         AND sc.start_date < ?2
         AND (sc.end_date IS NULL OR sc.end_date >= ?1)
         ORDER BY sc.sip_date"
    )?;

    let rows = stmt.query_map(params![start_date, end_date], |row| {
        let sip_date: i64 = row.get(5)?;
        let day = sip_date.max(1).min(28);
        let next = format!("{}-{:02}-{:02}", year, month, day);
        Ok(SipCalendarEntry {
            sip_id: row.get(0)?,
            holding_id: row.get(1)?,
            holding_name: row.get(2)?,
            amount: row.get(3)?,
            frequency: row.get(4)?,
            next_date: next,
        })
    })?;

    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn record_sip(conn: &Connection, sip_id: &str, date: &str, nav: Option<f64>) -> anyhow::Result<serde_json::Value> {
    let sip = get(conn, sip_id)?;
    let units = if let Some(n) = nav { sip.amount / n } else { 0.0 };

    if nav.is_some() {
        conn.execute(
            "INSERT OR REPLACE INTO nav_history (holding_id, date, nav) VALUES (?1, ?2, ?3)",
            params![sip.holding_id, date, nav],
        )?;
    }

    conn.execute(
        "UPDATE holdings SET quantity = COALESCE(quantity, 0) + ?1, \
         avg_price = CASE WHEN COALESCE(quantity, 0) = 0 THEN ?2 ELSE \
         ((COALESCE(avg_price, 0) * (COALESCE(quantity, 0) - ?1)) + ?3) / COALESCE(quantity, 0) END \
         WHERE id = ?4",
        params![units, nav.unwrap_or(0.0), sip.amount, sip.holding_id],
    )?;

    Ok(serde_json::json!({
        "sip_id": sip_id,
        "holding_id": sip.holding_id,
        "date": date,
        "nav": nav,
        "amount": sip.amount,
        "units_added": (units * 1000.0).round() / 1000.0,
    }))
}
```

- [ ] Verify: `cargo check` → SUCCESS
- [ ] Commit: `git add src/models/sip.rs src/models/mod.rs && git commit -m "feat(sip): add SIP model with config, calendar, recording, and NAV tracking"`

---

### Task 3: Create SIP CLI

**Files:**
- Create: `src/cli/sip.rs`
- Modify: `src/cli/mod.rs`
- Modify: `src/main.rs`

```rust
use clap::{Args, Subcommand};
use crate::core::output::OutputFormat;
use crate::models;

#[derive(Args)]
pub struct SipCmd {
    #[command(subcommand)]
    pub subcommand: SipSubCmd,
}

#[derive(Subcommand)]
pub enum SipSubCmd {
    #[command(about = "Create a new SIP")]
    Create(SipCreateArgs),

    #[command(about = "List SIPs")]
    List(SipListArgs),

    #[command(about = "Get SIP details")]
    Get(SipGetArgs),

    #[command(about = "Delete a SIP")]
    Delete(SipDeleteArgs),

    #[command(about = "Show upcoming SIP calendar")]
    Calendar(SipCalendarArgs),

    #[command(about = "Record a SIP installment")]
    Record(SipRecordArgs),

    #[command(about = "Set NAV for a fund")]
    Nav(NavArgs),
}

#[derive(Args)]
pub struct SipCreateArgs {
    #[arg(long)]
    pub id: String,

    #[arg(long = "holding")]
    pub holding_id: String,

    #[arg(long)]
    pub amount: f64,

    #[arg(long)]
    pub frequency: String,

    #[arg(long = "sip-date")]
    pub sip_date: i64,

    #[arg(long)]
    pub start_date: String,

    #[arg(long = "end-date")]
    pub end_date: Option<String>,
}

#[derive(Args)]
pub struct SipListArgs {
    #[arg(long)]
    pub status: Option<String>,
}

#[derive(Args)]
pub struct SipGetArgs {
    pub id: String,
}

#[derive(Args)]
pub struct SipDeleteArgs {
    pub id: String,
}

#[derive(Args)]
pub struct SipCalendarArgs {
    #[arg(long, default_value = "2026-06")]
    pub month: String,
}

#[derive(Args)]
pub struct SipRecordArgs {
    #[arg(long = "sip")]
    pub sip_id: String,

    #[arg(long)]
    pub date: Option<String>,

    #[arg(long)]
    pub nav: Option<f64>,
}

#[derive(Args)]
pub struct NavArgs {
    #[arg(long = "holding")]
    pub holding_id: String,

    #[arg(long)]
    pub date: String,

    #[arg(long)]
    pub nav: f64,
}

pub fn run(cmd: SipSubCmd, format: &OutputFormat, conn: &rusqlite::Connection) -> anyhow::Result<()> {
    let mut stdout = std::io::stdout();
    use rusqlite::params;

    match cmd {
        SipSubCmd::Create(args) => {
            let sip = models::sip::SipConfig {
                id: args.id,
                holding_id: args.holding_id,
                amount: args.amount,
                frequency: args.frequency,
                sip_date: args.sip_date,
                start_date: args.start_date,
                end_date: args.end_date,
                status: "active".to_string(),
                created_at: None,
            };
            models::sip::create(conn, &sip)?;
            format.write_message(&mut stdout, "SIP created")?;
        }
        SipSubCmd::List(args) => {
            let sips = if let Some(s) = args.status {
                models::sip::list_by_status(conn, &s)?
            } else {
                models::sip::list_all(conn)?
            };
            format.write(&mut stdout, &sips, None)?;
        }
        SipSubCmd::Get(args) => {
            let sip = models::sip::get(conn, &args.id)?;
            format.write_single(&mut stdout, &sip)?;
        }
        SipSubCmd::Delete(args) => {
            models::sip::delete(conn, &args.id)?;
            format.write_message(&mut stdout, &format!("SIP {} deleted", args.id))?;
        }
        SipSubCmd::Calendar(args) => {
            let parts: Vec<&str> = args.month.split('-').collect();
            let year: i32 = parts[0].parse()?;
            let month: u32 = parts[1].parse()?;
            let calendar = models::sip::get_calendar(conn, year, month)?;
            format.write_raw_json(&mut stdout, &serde_json::to_value(&calendar)?)?;
        }
        SipSubCmd::Record(args) => {
            let date = args.date.unwrap_or_else(|| chrono::Local::now().format("%Y-%m-%d").to_string());
            let result = models::sip::record_sip(conn, &args.sip_id, &date, args.nav)?;
            format.write_raw_json(&mut stdout, &result)?;
        }
        SipSubCmd::Nav(args) => {
            conn.execute(
                "INSERT OR REPLACE INTO nav_history (holding_id, date, nav) VALUES (?1, ?2, ?3)",
                params![args.holding_id, args.date, args.nav],
            )?;
            format.write_message(&mut stdout, "NAV recorded")?;
        }
    }
    Ok(())
}
```

Register in `src/cli/mod.rs`: `pub mod sip;` + `Sip(sip::SipCmd)` in Commands.
Register in `src/main.rs`: `Commands::Sip(cmd) => ...`.

- [ ] Verify: `cargo check` → SUCCESS
- [ ] Commit

---

### Task 4: Integration tests

Tests:
1. `test_sip_create_and_list` — create SIP, list it
2. `test_sip_get_and_delete` — get by ID, delete, verify gone
3. `test_sip_calendar` — create SIP for current month, verify shows up
4. `test_sip_record` — create holding + SIP, record SIP, verify holding quantity updated
5. `test_sip_duplicate_fails` — duplicate ID rejected
6. `test_sip_nav_set` — set NAV, verify stored

- [ ] Run: `cargo test --test integration test_sip` → PASS
- [ ] Commit

---

### Task 5: Full suite + dogfood QA

```bash
# Create holding
cargo run -- portfolio holding add --id mf-test --type mf --name "Test Fund" --avg-price 100 --quantity 0

# Create SIP
cargo run -- sip create --id sip-test --holding mf-test --amount 5000 --frequency monthly --sip-date 10 --start-date 2026-01-01

# List SIPs
cargo run -- sip list --format table

# Calendar
cargo run -- sip calendar --month 2026-06 --format json

# Record SIP
cargo run -- sip record --sip sip-test --nav 110 --format json

# Set NAV
cargo run -- sip nav set --holding mf-test --date 2026-06-15 --nav 115

# Check holding updated
cargo run -- portfolio holding get mf-test --format json

# Cleanup
cargo run -- sip delete sip-test
```

- [ ] Run full suite → merge → delete branch
