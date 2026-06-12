# Retirement Planning Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add retirement corpus calculator, withdrawal simulator, readiness scoring, retirement plans CRUD, and EPFO passbook import.

**Architecture:** A `retirement_plans` table stores parameters. A `retirement` CLI provides calculator/score/withdraw commands and plan CRUD. EPFO CSV parsing follows the existing `src/parsers/zerodha.rs` pattern, wired through `dokfin sync epfo`.

**Tech Stack:** Rust, rusqlite, clap (derive), serde_json, csv (existing dep), assert_cmd + predicates.

**Spec:** `docs/superpowers/specs/2026-06-11-retirement-planning-design.md`

---

### Task 1: Add retirement_plans table to migration

**Files:**
- Modify: `migrations/001_initial.sql`

- [ ] **Step 1: Add table DDL**

Append after the `net_worth_snapshots` block in `migrations/001_initial.sql`:

```sql
CREATE TABLE IF NOT EXISTS retirement_plans (
    id TEXT PRIMARY KEY,
    entity_id TEXT REFERENCES entities(id),
    monthly_expense REAL NOT NULL,
    current_age INTEGER NOT NULL,
    retire_age INTEGER NOT NULL,
    life_expectancy INTEGER NOT NULL,
    inflation REAL NOT NULL DEFAULT 6.0,
    expected_return REAL NOT NULL DEFAULT 8.0,
    corpus_needed REAL,
    created_at TEXT DEFAULT (datetime('now'))
);
```

- [ ] **Step 2: Verify migration applies**

Run: `cargo test --test integration test_config_init`
Expected: PASS

- [ ] **Step 3: Commit**

```bash
git add migrations/001_initial.sql
git commit -m "feat(retirement): add retirement_plans table to schema"
```

---

### Task 2: Create EPFO passbook CSV parser

**Files:**
- Create: `src/parsers/epfo.rs`
- Modify: `src/parsers/mod.rs`

- [ ] **Step 1: Write the parser**

Create `src/parsers/epfo.rs`:

```rust
use serde::Serialize;
use std::path::Path;

#[derive(Debug, Serialize)]
pub struct EpfoTransaction {
    pub date: String,
    pub description: String,
    pub amount: f64,
    pub balance: f64,
}

pub fn parse_passbook<P: AsRef<Path>>(path: P) -> anyhow::Result<Vec<EpfoTransaction>> {
    let mut reader = csv::Reader::from_path(path)?;
    let mut transactions = Vec::new();
    for result in reader.records() {
        let record = result?;
        if record.len() < 4 { continue; }
        let date = record.get(0).unwrap_or("").trim().to_string();
        if date.is_empty() || date.eq_ignore_ascii_case("date") { continue; }
        let transaction = EpfoTransaction {
            date,
            description: record.get(1).unwrap_or("").trim().to_string(),
            amount: record.get(2).unwrap_or("0").trim().parse().unwrap_or(0.0),
            balance: record.get(3).unwrap_or("0").trim().parse().unwrap_or(0.0),
        };
        transactions.push(transaction);
    }
    Ok(transactions)
}
```

- [ ] **Step 2: Register parser module**

In `src/parsers/mod.rs`, add:

```rust
pub mod epfo;
```

- [ ] **Step 3: Write unit test for EPFO parser**

Create `tests/unit/epfo_parser_test.rs` or write a test in `tests/integration/mod.rs`:

```rust
#[test]
fn test_epfo_parser() {
    let dir = tempdir().unwrap();
    let csv_path = dir.path().join("epfo.csv");
    std::fs::write(&csv_path, "Date,Description,Amount,Balance\n\
        2024-01-01,Employee Contribution,3000,80000\n\
        2024-01-01,Employer Contribution,3000,86000\n\
        2024-01-01,Interest,500,86500\n").unwrap();

    let transactions = dokfin::parsers::epfo::parse_passbook(&csv_path).unwrap();
    assert_eq!(transactions.len(), 3);
    assert_eq!(transactions[2].description, "Interest");
    assert_eq!(transactions[2].amount, 500.0);
    assert_eq!(transactions[2].balance, 86500.0);
}
```

Run: `cargo test test_epfo_parser`
Expected: PASS

- [ ] **Step 4: Commit**

```bash
git add src/parsers/epfo.rs src/parsers/mod.rs tests/integration/mod.rs
git commit -m "feat(retirement): add EPFO passbook CSV parser with unit test"
```

---

### Task 3: Create retirement plan model

**Files:**
- Create: `src/models/retirement.rs`
- Modify: `src/models/mod.rs`

- [ ] **Step 1: Write the model file**

Create `src/models/retirement.rs`:

```rust
use rusqlite::{Connection, params};
use serde::Serialize;
use anyhow::Context;
use crate::core::errors::DokfinError;

#[derive(Debug, Serialize)]
pub struct RetirementPlan {
    pub id: String,
    pub entity_id: Option<String>,
    pub monthly_expense: f64,
    pub current_age: i64,
    pub retire_age: i64,
    pub life_expectancy: i64,
    pub inflation: f64,
    pub expected_return: f64,
    pub corpus_needed: Option<f64>,
    pub created_at: Option<String>,
}

pub fn create(conn: &Connection, plan: &RetirementPlan) -> anyhow::Result<()> {
    let exists: bool = conn
        .query_row("SELECT COUNT(*) > 0 FROM retirement_plans WHERE id = ?1", params![plan.id], |row| row.get(0))
        .unwrap_or(false);
    if exists {
        return Err(DokfinError::AlreadyExists(format!("Retirement plan '{}' already exists", plan.id)).into());
    }
    conn.execute(
        "INSERT INTO retirement_plans (id, entity_id, monthly_expense, current_age, retire_age, life_expectancy, inflation, expected_return, corpus_needed) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            plan.id, plan.entity_id, plan.monthly_expense, plan.current_age, plan.retire_age,
            plan.life_expectancy, plan.inflation, plan.expected_return, plan.corpus_needed,
        ],
    ).context("Failed to create retirement plan")?;
    Ok(())
}

pub fn get(conn: &Connection, id: &str) -> anyhow::Result<RetirementPlan> {
    conn.query_row(
        "SELECT id, entity_id, monthly_expense, current_age, retire_age, life_expectancy, inflation, expected_return, corpus_needed, created_at \
         FROM retirement_plans WHERE id = ?1",
        params![id],
        |row| {
            Ok(RetirementPlan {
                id: row.get(0)?, entity_id: row.get(1)?, monthly_expense: row.get(2)?,
                current_age: row.get(3)?, retire_age: row.get(4)?, life_expectancy: row.get(5)?,
                inflation: row.get(6)?, expected_return: row.get(7)?,
                corpus_needed: row.get(8)?, created_at: row.get(9)?,
            })
        },
    ).map_err(|_| DokfinError::NotFound(format!("Retirement plan '{id}' not found")).into())
}

pub fn list_all(conn: &Connection) -> anyhow::Result<Vec<RetirementPlan>> {
    let mut stmt = conn.prepare(
        "SELECT id, entity_id, monthly_expense, current_age, retire_age, life_expectancy, inflation, expected_return, corpus_needed, created_at \
         FROM retirement_plans ORDER BY created_at DESC"
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(RetirementPlan {
            id: row.get(0)?, entity_id: row.get(1)?, monthly_expense: row.get(2)?,
            current_age: row.get(3)?, retire_age: row.get(4)?, life_expectancy: row.get(5)?,
            inflation: row.get(6)?, expected_return: row.get(7)?,
            corpus_needed: row.get(8)?, created_at: row.get(9)?,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn list_by_entity(conn: &Connection, entity_id: &str) -> anyhow::Result<Vec<RetirementPlan>> {
    let mut stmt = conn.prepare(
        "SELECT id, entity_id, monthly_expense, current_age, retire_age, life_expectancy, inflation, expected_return, corpus_needed, created_at \
         FROM retirement_plans WHERE entity_id = ?1 ORDER BY created_at DESC"
    )?;
    let rows = stmt.query_map(params![entity_id], |row| {
        Ok(RetirementPlan {
            id: row.get(0)?, entity_id: row.get(1)?, monthly_expense: row.get(2)?,
            current_age: row.get(3)?, retire_age: row.get(4)?, life_expectancy: row.get(5)?,
            inflation: row.get(6)?, expected_return: row.get(7)?,
            corpus_needed: row.get(8)?, created_at: row.get(9)?,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn delete(conn: &Connection, id: &str) -> anyhow::Result<()> {
    let deleted = conn.execute("DELETE FROM retirement_plans WHERE id = ?1", params![id])
        .context("Failed to delete retirement plan")?;
    if deleted == 0 {
        return Err(DokfinError::NotFound(format!("Retirement plan '{id}' not found")).into());
    }
    Ok(())
}
```

- [ ] **Step 2: Register model module**

In `src/models/mod.rs`, add after the snapshot line:

```rust
pub mod retirement;
```

- [ ] **Step 3: Verify compilation**

Run: `cargo check`
Expected: SUCCESS

- [ ] **Step 4: Commit**

```bash
git add src/models/retirement.rs src/models/mod.rs
git commit -m "feat(retirement): add retirement plan model with CRUD functions"
```

---

### Task 4: Create retirement CLI with calculators

**Files:**
- Create: `src/cli/retirement.rs`
- Modify: `src/cli/mod.rs` (register module and Commands enum)
- Modify: `src/cli/sync.rs` (add EPFO import)
- Modify: `src/main.rs` (dispatch)

- [ ] **Step 1: Create retirement CLI file**

Create `src/cli/retirement.rs`:

```rust
use clap::{Args, Subcommand};
use crate::core::output::OutputFormat;
use crate::models;

#[derive(Args)]
pub struct RetirementCmd {
    #[command(subcommand)]
    pub subcommand: RetirementSubCmd,
}

#[derive(Subcommand)]
pub enum RetirementSubCmd {
    #[command(about = "Calculate retirement corpus needed")]
    Corpus(CorpusArgs),

    #[command(about = "Simulate withdrawal phase")]
    Withdraw(WithdrawArgs),

    #[command(about = "Calculate retirement readiness score")]
    Score(ScoreArgs),

    #[command(about = "Manage retirement plans")]
    Plan(PlanCmd),
}

#[derive(Args)]
pub struct CorpusArgs {
    #[arg(long)]
    pub monthly_expense: f64,

    #[arg(long)]
    pub current_age: i64,

    #[arg(long)]
    pub retire_age: i64,

    #[arg(long, default_value = "85")]
    pub life_expectancy: i64,

    #[arg(long, default_value = "6.0")]
    pub inflation: f64,

    #[arg(long, default_value = "8.0")]
    pub expected_return: f64,

    #[arg(long, default_value = "25")]
    pub safety_margin_pct: f64,
}

#[derive(Args)]
pub struct WithdrawArgs {
    #[arg(long)]
    pub corpus: f64,

    #[arg(long)]
    pub rate: f64,

    #[arg(long, default_value = "30")]
    pub years: i64,
}

#[derive(Args)]
pub struct ScoreArgs {
    #[arg(long)]
    pub monthly_expense: Option<f64>,

    #[arg(long, default_value = "40")]
    pub current_age: i64,

    #[arg(long, default_value = "60")]
    pub retire_age: i64,

    #[arg(long, default_value = "85")]
    pub life_expectancy: i64,

    #[arg(long, default_value = "6.0")]
    pub inflation: f64,
}

#[derive(Args)]
pub struct PlanCmd {
    #[command(subcommand)]
    pub subcommand: PlanSubCmd,
}

#[derive(Subcommand)]
pub enum PlanSubCmd {
    #[command(about = "Create a retirement plan")]
    Create(PlanCreateArgs),

    #[command(about = "List retirement plans")]
    List(PlanListArgs),

    #[command(about = "Get retirement plan details")]
    Get(PlanGetArgs),

    #[command(about = "Delete a retirement plan")]
    Delete(PlanDeleteArgs),
}

#[derive(Args)]
pub struct PlanCreateArgs {
    #[arg(long)]
    pub id: String,

    #[arg(long)]
    pub entity_id: Option<String>,

    #[arg(long)]
    pub monthly_expense: f64,

    #[arg(long)]
    pub current_age: i64,

    #[arg(long)]
    pub retire_age: i64,

    #[arg(long, default_value = "85")]
    pub life_expectancy: i64,

    #[arg(long, default_value = "6.0")]
    pub inflation: f64,

    #[arg(long, default_value = "8.0")]
    pub expected_return: f64,
}

#[derive(Args)]
pub struct PlanListArgs {
    #[arg(long)]
    pub entity_id: Option<String>,
}

#[derive(Args)]
pub struct PlanGetArgs {
    pub id: String,
}

#[derive(Args)]
pub struct PlanDeleteArgs {
    pub id: String,
}

pub fn run(cmd: RetirementSubCmd, format: &OutputFormat, conn: &rusqlite::Connection) -> anyhow::Result<()> {
    let mut stdout = std::io::stdout();

    match cmd {
        RetirementSubCmd::Corpus(args) => {
            let years_to_retirement = (args.retire_age - args.current_age).max(1) as f64;
            let years_in_retirement = (args.life_expectancy - args.retire_age).max(1) as f64;

            let inflation_factor = (1.0 + args.inflation / 100.0).powf(years_to_retirement);
            let inflated_monthly = args.monthly_expense * inflation_factor;
            let base_corpus = inflated_monthly * 12.0 * years_in_retirement;
            let safety_multiplier = 1.0 + args.safety_margin_pct / 100.0;
            let corpus_needed = base_corpus * safety_multiplier;

            let result = serde_json::json!({
                "monthly_expense_now": args.monthly_expense,
                "monthly_expense_at_retirement": (inflated_monthly * 100.0).round() / 100.0,
                "years_to_retirement": args.retire_age - args.current_age,
                "years_in_retirement": args.life_expectancy - args.retire_age,
                "inflation": args.inflation,
                "safety_margin_pct": args.safety_margin_pct,
                "corpus_needed": (corpus_needed * 100.0).round() / 100.0,
                "current_age": args.current_age,
                "retire_age": args.retire_age,
            });
            format.write_raw_json(&mut stdout, &result)?;
        }
        RetirementSubCmd::Withdraw(args) => {
            let withdrawal_rate = args.rate / 100.0;
            let annual_withdrawal = args.corpus * withdrawal_rate;
            let mut schedule = Vec::new();
            let mut balance = args.corpus;

            for year in 1..=args.years {
                let withdrawal = annual_withdrawal.min(balance);
                balance -= withdrawal;
                schedule.push(serde_json::json!({
                    "year": year,
                    "opening_balance": (balance + withdrawal),
                    "withdrawal": withdrawal,
                    "closing_balance": balance,
                    "exhausted": balance <= 0.0,
                }));
                if balance <= 0.0 { break; }
            }

            let result = serde_json::json!({
                "corpus": args.corpus,
                "withdrawal_rate_pct": args.rate,
                "annual_withdrawal": annual_withdrawal,
                "projected_years": args.years,
                "years_until_exhaustion": schedule.iter().filter(|s| !s["exhausted"].as_bool().unwrap_or(true)).count(),
                "schedule": schedule,
            });
            format.write_raw_json(&mut stdout, &result)?;
        }
        RetirementSubCmd::Score(args) => {
            let monthly_expense = args.monthly_expense.unwrap_or(50000.0);
            let years_to_retirement = (args.retire_age - args.current_age).max(1) as f64;
            let years_in_retirement = (args.life_expectancy - args.retire_age).max(1) as f64;

            let inflation_factor = (1.0 + args.inflation / 100.0).powf(years_to_retirement);
            let inflated_monthly = monthly_expense * inflation_factor;
            let corpus_needed = inflated_monthly * 12.0 * years_in_retirement * 1.25;

            let mut current_retirement_assets = 0.0f64;

            if let Ok(ppf_accounts) = crate::models::ppf::list_all(conn) {
                current_retirement_assets += ppf_accounts.iter().map(|p| p.current_balance).sum::<f64>();
            }

            let _ = current_retirement_assets;

            let readiness_pct = if corpus_needed > 0.0 {
                ((current_retirement_assets / corpus_needed) * 100.0).min(100.0)
            } else { 0.0 };

            let result = serde_json::json!({
                "corpus_needed": (corpus_needed * 100.0).round() / 100.0,
                "current_retirement_assets": current_retirement_assets,
                "shortfall": ((corpus_needed - current_retirement_assets) * 100.0).round() / 100.0,
                "readiness_pct": (readiness_pct * 100.0).round() / 100.0,
                "monthly_expense": monthly_expense,
            });
            format.write_raw_json(&mut stdout, &result)?;
        }
        RetirementSubCmd::Plan(plan_cmd) => {
            match plan_cmd.subcommand {
                PlanSubCmd::Create(args) => {
                    let plan = models::retirement::RetirementPlan {
                        id: args.id,
                        entity_id: args.entity_id,
                        monthly_expense: args.monthly_expense,
                        current_age: args.current_age,
                        retire_age: args.retire_age,
                        life_expectancy: args.life_expectancy,
                        inflation: args.inflation,
                        expected_return: args.expected_return,
                        corpus_needed: None,
                        created_at: None,
                    };
                    models::retirement::create(conn, &plan)?;
                    format.write_message(&mut stdout, "Retirement plan created")?;
                }
                PlanSubCmd::List(args) => {
                    let plans = if let Some(eid) = args.entity_id {
                        models::retirement::list_by_entity(conn, &eid)?
                    } else {
                        models::retirement::list_all(conn)?
                    };
                    format.write(&mut stdout, &plans, None)?;
                }
                PlanSubCmd::Get(args) => {
                    let plan = models::retirement::get(conn, &args.id)?;
                    format.write_single(&mut stdout, &plan)?;
                }
                PlanSubCmd::Delete(args) => {
                    models::retirement::delete(conn, &args.id)?;
                    format.write_message(&mut stdout, &format!("Retirement plan {} deleted", args.id))?;
                }
            }
        }
    }
    Ok(())
}
```

- [ ] **Step 2: Add EPFO import to sync CLI**

In `src/cli/sync.rs`, add to `SyncSubCmd` enum:

```rust
    #[command(about = "Import EPFO passbook CSV")]
    Epfo(EpfoImportArgs),
```

Add the args struct:

```rust
#[derive(Args)]
pub struct EpfoImportArgs {
    pub file: String,
}
```

Add the match arm in `run()`:

```rust
        SyncSubCmd::Epfo(args) => {
            let transactions = crate::parsers::epfo::parse_passbook(&args.file)?;
            let result = serde_json::json!({
                "file": args.file,
                "transactions": transactions.len(),
                "total_employee_contribution": transactions.iter()
                    .filter(|t| t.description.to_lowercase().contains("employee contribution"))
                    .map(|t| t.amount).sum::<f64>(),
                "total_employer_contribution": transactions.iter()
                    .filter(|t| t.description.to_lowercase().contains("employer contribution"))
                    .map(|t| t.amount).sum::<f64>(),
                "current_balance": transactions.last().map(|t| t.balance).unwrap_or(0.0),
            });
            format.write_raw_json(&mut stdout, &result)?;
        }
```

- [ ] **Step 3: Register CLI module and dispatch**

In `src/cli/mod.rs`, add `pub mod retirement;` after existing `pub mod` lines.

Add to `Commands` enum:

```rust
    #[command(about = "Retirement planning and calculators")]
    Retirement(retirement::RetirementCmd),
```

In `src/main.rs`, add the dispatch arm:

```rust
        Commands::Retirement(cmd) => dokfin::cli::retirement::run(cmd.subcommand, &format, &conn)?,
```

- [ ] **Step 4: Verify compilation**

Run: `cargo check`
Expected: SUCCESS

- [ ] **Step 5: Quick smoke test — corpus calculator**

Run: `cargo run -- retirement corpus --monthly-expense 50000 --current-age 40 --retire-age 60 --format json`
Expected: JSON output with `corpus_needed` > 0, `years_to_retirement: 20`

- [ ] **Step 6: Quick smoke test — withdrawal simulator**

Run: `cargo run -- retirement withdraw --corpus 20000000 --rate 4 --years 30 --format json`
Expected: JSON with `schedule` array, `years_until_exhaustion` > 0

- [ ] **Step 7: Commit**

```bash
git add src/cli/retirement.rs src/cli/sync.rs src/cli/mod.rs src/main.rs
git commit -m "feat(retirement): add retirement CLI with corpus/withdraw/score calculators + EPFO sync"
```

---

### Task 5: Integration test — retirement corpus calculator

**Files:**
- Modify: `tests/integration/mod.rs`

- [ ] **Step 1: Write the test**

Append to `tests/integration/mod.rs`:

```rust
// ===== Retirement Tests =====

#[test]
fn test_retirement_corpus_calculator() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args([
        "retirement", "corpus",
        "--monthly-expense", "50000",
        "--current-age", "40",
        "--retire-age", "60",
        "--format", "json",
    ]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());

    let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let corpus = result["corpus_needed"].as_f64().unwrap();
    assert!(corpus > 0.0);
    assert_eq!(result["current_age"].as_i64().unwrap(), 40);
    assert_eq!(result["retire_age"].as_i64().unwrap(), 60);
    assert_eq!(result["years_to_retirement"].as_i64().unwrap(), 20);
    assert_eq!(result["years_in_retirement"].as_i64().unwrap(), 25);
    assert!(result["monthly_expense_at_retirement"].as_f64().unwrap() > 50000.0);
}

#[test]
fn test_retirement_withdraw_simulator() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args([
        "retirement", "withdraw",
        "--corpus", "20000000",
        "--rate", "4",
        "--years", "30",
        "--format", "json",
    ]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());

    let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(result["corpus"].as_f64().unwrap(), 20000000.0);
    assert_eq!(result["withdrawal_rate_pct"].as_f64().unwrap(), 4.0);
    assert_eq!(result["annual_withdrawal"].as_f64().unwrap(), 800000.0);
    assert!(result["schedule"].as_array().unwrap().len() >= 1);
    assert_eq!(result["schedule"].as_array().unwrap()[0]["year"].as_i64().unwrap(), 1);
}

#[test]
fn test_retirement_score() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args([
        "retirement", "score",
        "--monthly-expense", "50000",
        "--current-age", "40",
        "--retire-age", "60",
        "--format", "json",
    ]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());

    let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(result["corpus_needed"].as_f64().unwrap() > 0.0);
    assert!(result["readiness_pct"].as_f64().unwrap() >= 0.0);
    assert!(result["readiness_pct"].as_f64().unwrap() <= 100.0);
    assert!(result["shortfall"].as_f64().unwrap() >= 0.0);
}

#[test]
fn test_retirement_score_default_expense() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["retirement", "score", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());

    let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(result["monthly_expense"].as_f64().unwrap(), 50000.0);
}

#[test]
fn test_retirement_plan_create_and_list() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args([
        "retirement", "plan", "create",
        "--id", "rp-test",
        "--monthly-expense", "60000",
        "--current-age", "45",
        "--retire-age", "65",
        "--life-expectancy", "90",
        "--inflation", "7.0",
        "--expected-return", "9.0",
    ]);
    cmd.assert().success()
        .stdout(predicate::str::contains("Retirement plan created"));

    let mut cmd = dokfin(&dir);
    cmd.args(["retirement", "plan", "list", "--format", "json"]);
    let output = cmd.output().unwrap();
    let plans: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(plans.len(), 1);
    assert_eq!(plans[0]["id"], "rp-test");
    assert_eq!(plans[0]["monthly_expense"].as_f64().unwrap(), 60000.0);
    assert_eq!(plans[0]["current_age"].as_i64().unwrap(), 45);
}

#[test]
fn test_retirement_plan_get_and_delete() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args([
        "retirement", "plan", "create",
        "--id", "rp-del",
        "--monthly-expense", "40000",
        "--current-age", "35",
        "--retire-age", "55",
    ]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["retirement", "plan", "get", "rp-del", "--format", "json"]);
    let output = cmd.output().unwrap();
    let plan: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(plan["id"], "rp-del");

    let mut cmd = dokfin(&dir);
    cmd.args(["retirement", "plan", "delete", "rp-del"]);
    cmd.assert().success()
        .stdout(predicate::str::contains("Retirement plan rp-del deleted"));

    let mut cmd = dokfin(&dir);
    cmd.args(["retirement", "plan", "get", "rp-del", "--format", "json"]);
    cmd.assert().code(2); // NotFound
}

#[test]
fn test_retirement_plan_duplicate_fails() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args([
        "retirement", "plan", "create",
        "--id", "dup-test",
        "--monthly-expense", "30000",
        "--current-age", "30",
        "--retire-age", "60",
    ]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args([
        "retirement", "plan", "create",
        "--id", "dup-test",
        "--monthly-expense", "30000",
        "--current-age", "30",
        "--retire-age", "60",
    ]);
    cmd.assert().code(2);
}

#[test]
fn test_epfo_sync_import() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let csv_path = dir.path().join("epfo.csv");
    std::fs::write(&csv_path, "Date,Description,Amount,Balance\n\
        2024-01-01,Employee Contribution,3000,80000\n\
        2024-01-01,Employer Contribution,3000,86000\n\
        2024-03-31,Interest,1200,87200\n").unwrap();

    let mut cmd = dokfin(&dir);
    cmd.args(["sync", "epfo", csv_path.to_str().unwrap(), "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());

    let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(result["transactions"].as_u64().unwrap(), 3);
    assert_eq!(result["total_employee_contribution"].as_f64().unwrap(), 3000.0);
    assert_eq!(result["total_employer_contribution"].as_f64().unwrap(), 3000.0);
    assert_eq!(result["current_balance"].as_f64().unwrap(), 87200.0);
}
```

- [ ] **Step 2: Run all retirement tests**

Run: `cargo test --test integration test_retirement`
Expected: All 7 PASS (corpus, withdraw, score, score_default, plan_create_list, plan_get_delete, plan_duplicate)

- [ ] **Step 3: Run all EPFO tests**

Run: `cargo test test_epfo`
Expected: 2 PASS (parser unit test + sync integration test)

- [ ] **Step 4: Commit**

```bash
git add tests/integration/mod.rs && git commit -m "test(retirement): add integration tests for retirement calculators and EPFO sync"
```

---

### Task 6: Full test suite and dogfood QA

**Files:**
- None

- [ ] **Step 1: Run full test suite**

Run: `cargo test`
Expected: All tests PASS

- [ ] **Step 2: Dogfood QA — real-world scenario**

Run all the following commands sequentially and verify outputs:

```bash
# Scenario: 40-year-old, ₹50K monthly expenses, retiring at 60, living till 85
cargo run -- retirement corpus --monthly-expense 50000 --current-age 40 --retire-age 60 --format json
# Expected: ~1.5-2 crore corpus needed (inflation-adjusted)

# Scenario: ₹2Cr corpus, 4% withdrawal rate, 30-year retirement
cargo run -- retirement withdraw --corpus 20000000 --rate 4 --years 30 --format json
# Expected: ₹8L annual withdrawal, 25+ years of withdrawals

# Scenario: Readiness score with current retirement savings
cargo run -- retirement score --monthly-expense 50000 --current-age 40 --format json
# Expected: score between 0-100%

# Scenario: Create a retirement plan
cargo run -- retirement plan create --id my-retirement --monthly-expense 50000 --current-age 40 --retire-age 60

# Scenario: List plans
cargo run -- retirement plan list --format table
# Expected: Table with my-retirement row

# Scenario: Get specific plan
cargo run -- retirement plan get my-retirement --format json
# Expected: Full plan details

# Scenario: Delete plan
cargo run -- retirement plan delete my-retirement
# Expected: "Retirement plan my-retirement deleted"

# Scenario: EPFO import (with sample CSV)
echo "Date,Description,Amount,Balance
2024-01-01,Employee Contribution,3000,80000
2024-01-01,Employer Contribution,3000,86000
2024-06-30,Interest,1500,87500" > /tmp/epfo_test.csv
cargo run -- sync epfo /tmp/epfo_test.csv --format json
# Expected: 3 transactions, current balance ₹87,500
rm /tmp/epfo_test.csv
```

- [ ] **Step 3: Commit** (if any fixups needed from QA)

```bash
git add -A && git commit -m "chore: finalize retirement feature with dogfood QA"
```
