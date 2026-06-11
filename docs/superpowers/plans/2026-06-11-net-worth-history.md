# Net Worth History Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add manual net worth snapshots with full category breakdown, list/get/history/delta/delete commands.

**Architecture:** A `net_worth_snapshots` table stores each snapshot as JSON breakdown + numeric totals. The model layer provides CRUD, CLI wraps it. `take` reuses the existing `reports::networth::calculate()` to generate the breakdown JSON. `delta` computes per-category diffs in the CLI layer. History computes growth percentages from adjacent snapshots.

**Tech Stack:** Rust, rusqlite, clap (derive), serde_json, comfy-table, assert_cmd + predicates for tests.

---

### Task 1: Add snapshot table to migration

**Files:**
- Modify: `migrations/001_initial.sql`

- [ ] **Step 1: Add the table DDL**

Append to the end of `migrations/001_initial.sql`:

```sql
CREATE TABLE IF NOT EXISTS net_worth_snapshots (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    taken_at TEXT NOT NULL DEFAULT (datetime('now')),
    label TEXT,
    total_assets REAL NOT NULL,
    total_liabilities REAL NOT NULL,
    net_worth REAL NOT NULL,
    breakdown TEXT NOT NULL
);
```

- [ ] **Step 2: Verify migration applies with existing tests**

Run: `cargo test --test integration test_config_init`
Expected: PASS (migration runs idempotently on init)

- [ ] **Step 3: Commit**

```bash
git add migrations/001_initial.sql
git commit -m "feat(snapshot): add net_worth_snapshots table to schema"
```

---

### Task 2: Create snapshot model

**Files:**
- Create: `src/models/snapshot.rs`
- Modify: `src/models/mod.rs`

- [ ] **Step 1: Write the model file**

Create `src/models/snapshot.rs`:

```rust
use rusqlite::{Connection, params};
use serde::Serialize;
use anyhow::Context;
use crate::core::errors::DokfinError;

#[derive(Debug, Serialize)]
pub struct Snapshot {
    pub id: i64,
    pub taken_at: String,
    pub label: Option<String>,
    pub total_assets: f64,
    pub total_liabilities: f64,
    pub net_worth: f64,
    pub breakdown: String,
}

pub fn create(
    conn: &Connection,
    label: Option<&str>,
    total_assets: f64,
    total_liabilities: f64,
    net_worth: f64,
    breakdown: &str,
) -> anyhow::Result<i64> {
    conn.execute(
        "INSERT INTO net_worth_snapshots (label, total_assets, total_liabilities, net_worth, breakdown) \
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![label, total_assets, total_liabilities, net_worth, breakdown],
    ).context("Failed to create snapshot")?;

    Ok(conn.last_insert_rowid())
}

pub fn get(conn: &Connection, id: i64) -> anyhow::Result<Snapshot> {
    conn.query_row(
        "SELECT id, taken_at, label, total_assets, total_liabilities, net_worth, breakdown \
         FROM net_worth_snapshots WHERE id = ?1",
        params![id],
        |row| {
            Ok(Snapshot {
                id: row.get(0)?,
                taken_at: row.get(1)?,
                label: row.get(2)?,
                total_assets: row.get(3)?,
                total_liabilities: row.get(4)?,
                net_worth: row.get(5)?,
                breakdown: row.get(6)?,
            })
        },
    ).map_err(|_| DokfinError::NotFound(format!("Snapshot '{id}' not found")).into())
}

pub fn list_all(conn: &Connection, limit: Option<i64>) -> anyhow::Result<Vec<Snapshot>> {
    let mut stmt = conn.prepare(
        "SELECT id, taken_at, label, total_assets, total_liabilities, net_worth, breakdown \
         FROM net_worth_snapshots ORDER BY taken_at DESC LIMIT ?1"
    )?;

    let rows = stmt.query_map(params![limit.unwrap_or(50)], |row| {
        Ok(Snapshot {
            id: row.get(0)?,
            taken_at: row.get(1)?,
            label: row.get(2)?,
            total_assets: row.get(3)?,
            total_liabilities: row.get(4)?,
            net_worth: row.get(5)?,
            breakdown: row.get(6)?,
        })
    })?;

    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn delete(conn: &Connection, id: i64) -> anyhow::Result<()> {
    let deleted = conn.execute(
        "DELETE FROM net_worth_snapshots WHERE id = ?1",
        params![id],
    ).context("Failed to delete snapshot")?;

    if deleted == 0 {
        return Err(DokfinError::NotFound(format!("Snapshot '{id}' not found")).into());
    }
    Ok(())
}
```

- [ ] **Step 2: Register the model module**

In `src/models/mod.rs`, add a new line at the bottom (order doesn't matter; place after existing `pub mod` lines):

```
pub mod snapshot;
```

- [ ] **Step 3: Verify compilation**

Run: `cargo check`
Expected: SUCCESS (model compiles)

- [ ] **Step 4: Commit**

```bash
git add src/models/snapshot.rs src/models/mod.rs
git commit -m "feat(snapshot): add snapshot model with CRUD functions"
```

---

### Task 3: Create snapshot CLI (take command)

**Files:**
- Create: `src/cli/snapshot.rs`
- Modify: `src/cli/mod.rs`

- [ ] **Step 1: Create the CLI file**

Create `src/cli/snapshot.rs`:

```rust
use clap::{Args, Subcommand};
use crate::core::output::OutputFormat;
use crate::models;

#[derive(Args)]
pub struct SnapshotCmd {
    #[command(subcommand)]
    pub subcommand: SnapshotSubCmd,
}

#[derive(Subcommand)]
pub enum SnapshotSubCmd {
    #[command(about = "Take a net worth snapshot")]
    Take(SnapshotTakeArgs),

    #[command(about = "List snapshots")]
    List(SnapshotListArgs),

    #[command(about = "Get snapshot details")]
    Get(SnapshotGetArgs),

    #[command(about = "Show snapshot history with growth percentages")]
    History(SnapshotHistoryArgs),

    #[command(about = "Compare two snapshots side-by-side")]
    Delta(SnapshotDeltaArgs),

    #[command(about = "Delete a snapshot")]
    Delete(SnapshotDeleteArgs),
}

#[derive(Args)]
pub struct SnapshotTakeArgs {
    #[arg(long)]
    pub label: Option<String>,
}

#[derive(Args)]
pub struct SnapshotListArgs {
    #[arg(long, default_value = "50")]
    pub limit: i64,
}

#[derive(Args)]
pub struct SnapshotGetArgs {
    pub id: i64,
}

#[derive(Args)]
pub struct SnapshotHistoryArgs {
    #[arg(long, default_value = "12")]
    pub limit: i64,
}

#[derive(Args)]
pub struct SnapshotDeltaArgs {
    pub id1: i64,
    pub id2: i64,
}

#[derive(Args)]
pub struct SnapshotDeleteArgs {
    pub id: i64,
}

pub fn run(cmd: SnapshotSubCmd, format: &OutputFormat, conn: &rusqlite::Connection) -> anyhow::Result<()> {
    let mut stdout = std::io::stdout();

    match cmd {
        SnapshotSubCmd::Take(args) => {
            let report = crate::reports::networth::calculate(conn, None, None)?;
            let total_assets = report["total_assets"].as_f64().unwrap_or(0.0);
            let total_liabilities = report["total_liabilities"].as_f64().unwrap_or(0.0);
            let net_worth = report["net_worth"].as_f64().unwrap_or(0.0);
            let breakdown = serde_json::to_string(&report)?;

            let id = models::snapshot::create(
                conn,
                args.label.as_deref(),
                total_assets,
                total_liabilities,
                net_worth,
                &breakdown,
            )?;

            let snapshot = models::snapshot::get(conn, id)?;
            let out = serde_json::json!({
                "id": snapshot.id,
                "taken_at": snapshot.taken_at,
                "label": snapshot.label,
                "total_assets": snapshot.total_assets,
                "total_liabilities": snapshot.total_liabilities,
                "net_worth": snapshot.net_worth,
                "breakdown": serde_json::from_str::<serde_json::Value>(&snapshot.breakdown).unwrap_or_default(),
            });
            format.write_raw_json(&mut stdout, &out)?;
        }
        SnapshotSubCmd::List(args) => {
            let snapshots = models::snapshot::list_all(conn, Some(args.limit))?;
            format.write(&mut stdout, &snapshots, None)?;
        }
        SnapshotSubCmd::Get(args) => {
            let snapshot = models::snapshot::get(conn, args.id)?;
            let out = serde_json::json!({
                "id": snapshot.id,
                "taken_at": snapshot.taken_at,
                "label": snapshot.label,
                "total_assets": snapshot.total_assets,
                "total_liabilities": snapshot.total_liabilities,
                "net_worth": snapshot.net_worth,
                "breakdown": serde_json::from_str::<serde_json::Value>(&snapshot.breakdown).unwrap_or_default(),
            });
            format.write_raw_json(&mut stdout, &out)?;
        }
        SnapshotSubCmd::History(args) => {
            let snapshots = models::snapshot::list_all(conn, Some(args.limit))?;
            let mut result: Vec<serde_json::Value> = Vec::new();

            for (i, s) in snapshots.iter().enumerate() {
                let mut item = serde_json::json!({
                    "id": s.id,
                    "taken_at": s.taken_at,
                    "label": s.label,
                    "total_assets": s.total_assets,
                    "total_liabilities": s.total_liabilities,
                    "net_worth": s.net_worth,
                    "growth_pct": null,
                });

                if i + 1 < snapshots.len() {
                    let prev = &snapshots[i + 1];
                    if prev.net_worth != 0.0 {
                        let pct = ((s.net_worth - prev.net_worth) / prev.net_worth.abs()) * 100.0;
                        item["growth_pct"] = serde_json::json!((pct * 100.0).round() / 100.0);
                    } else if s.net_worth != 0.0 {
                        item["growth_pct"] = serde_json::Value::Null;
                    } else {
                        item["growth_pct"] = serde_json::json!(0.0);
                    }
                }
                result.push(item);
            }

            format.write_raw_json(&mut stdout, &serde_json::Value::Array(result))?;
        }
        SnapshotSubCmd::Delta(args) => {
            let s1 = models::snapshot::get(conn, args.id1)?;
            let s2 = models::snapshot::get(conn, args.id2)?;

            let b1: serde_json::Value = serde_json::from_str(&s1.breakdown)?;
            let b2: serde_json::Value = serde_json::from_str(&s2.breakdown)?;

            let cat = |b: &serde_json::Value, path: &[&str]| -> f64 {
                let mut v = b;
                for p in path {
                    v = match v.get(*p) { Some(x) => x, None => return 0.0 };
                }
                v.as_f64().unwrap_or(0.0)
            };

            let diff = |v1: f64, v2: f64| -> serde_json::Value {
                let change = v2 - v1;
                let pct = if v1 != 0.0 { (change / v1.abs()) * 100.0 } else if v2 != 0.0 { f64::NAN } else { 0.0 };
                serde_json::json!({
                    "from": v1,
                    "to": v2,
                    "change": change,
                    "change_pct": if pct.is_nan() { serde_json::Value::Null } else { serde_json::json!((pct * 100.0).round() / 100.0) }
                })
            };

            let result = serde_json::json!({
                "snapshot_1": { "id": s1.id, "taken_at": s1.taken_at, "label": s1.label },
                "snapshot_2": { "id": s2.id, "taken_at": s2.taken_at, "label": s2.label },
                "deltas": {
                    "total_assets": diff(s1.total_assets, s2.total_assets),
                    "total_liabilities": diff(s1.total_liabilities, s2.total_liabilities),
                    "net_worth": diff(s1.net_worth, s2.net_worth),
                    "gold": diff(cat(&b1, &["assets", "gold", "total"]), cat(&b2, &["assets", "gold", "total"])),
                    "properties": diff(
                        b1["assets"]["properties"].as_array().map_or(0.0, |a| a.iter().filter_map(|x| x["value"].as_f64()).sum()),
                        b2["assets"]["properties"].as_array().map_or(0.0, |a| a.iter().filter_map(|x| x["value"].as_f64()).sum()),
                    ),
                    "fixed_deposits": diff(
                        b1["assets"]["fixed_deposits"].as_array().map_or(0.0, |a| a.iter().filter_map(|x| x["value"].as_f64()).sum()),
                        b2["assets"]["fixed_deposits"].as_array().map_or(0.0, |a| a.iter().filter_map(|x| x["value"].as_f64()).sum()),
                    ),
                    "stocks": diff(
                        b1["assets"]["stocks"].as_array().map_or(0.0, |a| a.iter().filter_map(|x| x["value"].as_f64()).sum()),
                        b2["assets"]["stocks"].as_array().map_or(0.0, |a| a.iter().filter_map(|x| x["value"].as_f64()).sum()),
                    ),
                    "mutual_funds": diff(
                        b1["assets"]["mutual_funds"].as_array().map_or(0.0, |a| a.iter().filter_map(|x| x["value"].as_f64()).sum()),
                        b2["assets"]["mutual_funds"].as_array().map_or(0.0, |a| a.iter().filter_map(|x| x["value"].as_f64()).sum()),
                    ),
                    "ppf_accounts": diff(
                        b1["assets"]["ppf_accounts"].as_array().map_or(0.0, |a| a.iter().filter_map(|x| x["value"].as_f64()).sum()),
                        b2["assets"]["ppf_accounts"].as_array().map_or(0.0, |a| a.iter().filter_map(|x| x["value"].as_f64()).sum()),
                    ),
                    "journal_liabilities": diff(
                        b1["liabilities"].as_array().map_or(0.0, |a| a.iter().filter_map(|x| x["balance"].as_f64()).sum()),
                        b2["liabilities"].as_array().map_or(0.0, |a| a.iter().filter_map(|x| x["balance"].as_f64()).sum()),
                    ),
                    "loans": diff(
                        b1["loans"].as_array().map_or(0.0, |a| a.iter().filter_map(|x| x["balance"].as_f64()).sum()),
                        b2["loans"].as_array().map_or(0.0, |a| a.iter().filter_map(|x| x["balance"].as_f64()).sum()),
                    ),
                }
            });

            format.write_raw_json(&mut stdout, &result)?;
        }
        SnapshotSubCmd::Delete(args) => {
            models::snapshot::delete(conn, args.id)?;
            format.write_message(&mut stdout, &format!("Snapshot {} deleted", args.id))?;
        }
    }
    Ok(())
}
```

- [ ] **Step 2: Register the CLI module**

In `src/cli/mod.rs`, add after the existing `pub mod` lines:

```rust
pub mod snapshot;
```

And add to the `Commands` enum (after the `Invoice` variant):

```rust
    #[command(about = "Net worth snapshots and history")]
    Snapshot(snapshot::SnapshotCmd),
```

- [ ] **Step 3: Register in main.rs dispatch**

In `src/main.rs`, add a match arm in the `run()` function — place after the `Invoice` arm:

```rust
        Commands::Snapshot(cmd) => dokfin::cli::snapshot::run(cmd.subcommand, &format, &conn)?,
```

- [ ] **Step 4: Verify compilation**

Run: `cargo check`
Expected: SUCCESS

- [ ] **Step 5: Commit**

```bash
git add src/cli/snapshot.rs src/cli/mod.rs src/main.rs
git commit -m "feat(snapshot): add snapshot CLI with take/list/get/history/delta/delete"
```

---

### Task 4: Integration test — snapshot take (empty DB)

**Files:**
- Modify: `tests/integration/mod.rs`

- [ ] **Step 1: Write the test**

Append to `tests/integration/mod.rs` (before the final line):

```rust
#[test]
fn test_snapshot_take_empty() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["snapshot", "take", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());

    let snap: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(snap["total_assets"].as_f64().unwrap(), 0.0);
    assert_eq!(snap["total_liabilities"].as_f64().unwrap(), 0.0);
    assert_eq!(snap["net_worth"].as_f64().unwrap(), 0.0);
    assert!(snap["id"].as_i64().is_some());
    assert!(snap["breakdown"]["assets"]["bank_balances"].is_array());
    assert!(snap["breakdown"]["assets"]["gold"]["items"].is_array());
    assert!(snap["breakdown"]["loans"].is_array());
}
```

- [ ] **Step 2: Run test**

Run: `cargo test --test integration test_snapshot_take_empty`
Expected: PASS

- [ ] **Step 3: Commit**

```bash
git add tests/integration/mod.rs
git commit -m "test(snapshot): add integration test for snapshot take on empty DB"
```

---

### Task 5: Integration test — snapshot take with data

**Files:**
- Modify: `tests/integration/mod.rs`

- [ ] **Step 1: Write the test**

Append to `tests/integration/mod.rs`:

```rust
#[test]
fn test_snapshot_take_with_data() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    // Seed ledger data that adds to net worth
    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "book", "create", "--id", "b1", "--name", "Book1"]);
    cmd.assert().success();

    for (id, atype) in [("bank", "asset"), ("salary", "income")] {
        let mut cmd = dokfin(&dir);
        cmd.args(["ledger", "account", "create", "--id", id, "--book", "b1", "--name", id, "--type", atype]);
        cmd.assert().success();
    }

    let mut cmd = dokfin(&dir);
    cmd.args([
        "ledger", "entry", "create",
        "--book", "b1", "--date", "2025-06-01", "--narration", "Salary",
        "--lines", "bank:d:75000,salary:c:75000",
    ]);
    cmd.assert().success();

    // Take snapshot
    let mut cmd = dokfin(&dir);
    cmd.args(["snapshot", "take", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());

    let snap: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(snap["net_worth"].as_f64().unwrap(), 75000.0);
    assert_eq!(snap["total_assets"].as_f64().unwrap(), 75000.0);
    assert_eq!(snap["total_liabilities"].as_f64().unwrap(), 0.0);
    assert_eq!(snap["breakdown"]["assets"]["bank_balances"].as_array().unwrap().len(), 1);
    assert_eq!(snap["breakdown"]["assets"]["bank_balances"][0]["balance"].as_f64().unwrap(), 75000.0);
}
```

- [ ] **Step 2: Run test**

Run: `cargo test --test integration test_snapshot_take_with_data`
Expected: PASS

- [ ] **Step 3: Commit**

```bash
git add tests/integration/mod.rs
git commit -m "test(snapshot): add integration test for snapshot take with ledger data"
```

---

### Task 6: Integration test — snapshot take with label

**Files:**
- Modify: `tests/integration/mod.rs`

- [ ] **Step 1: Write the test**

Append to `tests/integration/mod.rs`:

```rust
#[test]
fn test_snapshot_take_with_label() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["snapshot", "take", "--label", "Before Diwali 2025", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());

    let snap: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(snap["label"].as_str().unwrap(), "Before Diwali 2025");
}
```

- [ ] **Step 2: Run test**

Run: `cargo test --test integration test_snapshot_take_with_label`
Expected: PASS

- [ ] **Step 3: Commit**

```bash
git add tests/integration/mod.rs
git commit -m "test(snapshot): add integration test for snapshot label"
```

---

### Task 7: Integration test — snapshot list and limit

**Files:**
- Modify: `tests/integration/mod.rs`

- [ ] **Step 1: Write the test**

Append to `tests/integration/mod.rs`:

```rust
#[test]
fn test_snapshot_list_and_limit() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    // Take 3 snapshots
    for _ in 0..3 {
        let mut cmd = dokfin(&dir);
        cmd.args(["snapshot", "take"]);
        cmd.assert().success();
    }

    // List all (default limit 50)
    let mut cmd = dokfin(&dir);
    cmd.args(["snapshot", "list", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());
    let snapshots: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(snapshots.len(), 3);
    // Should be ordered by taken_at DESC (newest first)
    assert!(snapshots[0]["taken_at"].as_str().unwrap() >= snapshots[1]["taken_at"].as_str().unwrap());

    // List with limit
    let mut cmd = dokfin(&dir);
    cmd.args(["snapshot", "list", "--limit", "2", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());
    let snapshots: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(snapshots.len(), 2);
}
```

- [ ] **Step 2: Run test**

Run: `cargo test --test integration test_snapshot_list_and_limit`
Expected: PASS

- [ ] **Step 3: Commit**

```bash
git add tests/integration/mod.rs
git commit -m "test(snapshot): add integration test for snapshot list and limit"
```

---

### Task 8: Integration test — snapshot get

**Files:**
- Modify: `tests/integration/mod.rs`

- [ ] **Step 1: Write the test**

Append to `tests/integration/mod.rs`:

```rust
#[test]
fn test_snapshot_get() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    // Take a snapshot
    let mut cmd = dokfin(&dir);
    cmd.args(["snapshot", "take", "--format", "json"]);
    let output = cmd.output().unwrap();
    let created: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let id = created["id"].as_i64().unwrap();

    // Get it
    let mut cmd = dokfin(&dir);
    cmd.args(["snapshot", "get", &id.to_string(), "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());
    let snap: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(snap["id"].as_i64().unwrap(), id);
}

#[test]
fn test_snapshot_get_not_found() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["snapshot", "get", "99999", "--format", "json"]);
    cmd.assert().code(2); // DokfinError::NotFound
}
```

- [ ] **Step 2: Run tests**

Run: `cargo test --test integration test_snapshot_get`
Expected: PASS (both tests)

- [ ] **Step 3: Commit**

```bash
git add tests/integration/mod.rs
git commit -m "test(snapshot): add integration tests for snapshot get"
```

---

### Task 9: Integration test — snapshot history

**Files:**
- Modify: `tests/integration/mod.rs`

- [ ] **Step 1: Write the test using direct DB inserts for known values**

Append to `tests/integration/mod.rs`:

```rust
#[test]
fn test_snapshot_history() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    // Insert 3 snapshots directly with known values
    let db_path = test_db_path(&dir);
    let conn = rusqlite::Connection::open(&db_path).unwrap();
    // Snapshot 3 (newest): net worth 150000
    conn.execute(
        "INSERT INTO net_worth_snapshots (taken_at, label, total_assets, total_liabilities, net_worth, breakdown) \
         VALUES ('2025-06-03T10:00:00', NULL, 180000.0, 30000.0, 150000.0, '{}')",
        [],
    ).unwrap();
    // Snapshot 2: net worth 120000
    conn.execute(
        "INSERT INTO net_worth_snapshots (taken_at, label, total_assets, total_liabilities, net_worth, breakdown) \
         VALUES ('2025-06-02T10:00:00', NULL, 150000.0, 30000.0, 120000.0, '{}')",
        [],
    ).unwrap();
    // Snapshot 1 (oldest): net worth 100000
    conn.execute(
        "INSERT INTO net_worth_snapshots (taken_at, label, total_assets, total_liabilities, net_worth, breakdown) \
         VALUES ('2025-06-01T10:00:00', NULL, 130000.0, 30000.0, 100000.0, '{}')",
        [],
    ).unwrap();

    let mut cmd = dokfin(&dir);
    cmd.args(["snapshot", "history", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());

    let history: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(history.len(), 3);

    // Newest (index 0): 150k, growth from 120k = 25%
    assert_eq!(history[0]["net_worth"].as_f64().unwrap(), 150000.0);
    assert_eq!(history[0]["growth_pct"].as_f64().unwrap(), 25.0);

    // Middle (index 1): 120k, growth from 100k = 20%
    assert_eq!(history[1]["net_worth"].as_f64().unwrap(), 120000.0);
    assert_eq!(history[1]["growth_pct"].as_f64().unwrap(), 20.0);

    // Oldest (index 2): 100k, no previous snapshot to compare
    assert_eq!(history[2]["net_worth"].as_f64().unwrap(), 100000.0);
    assert!(history[2]["growth_pct"].is_null());
}
```

- [ ] **Step 2: Run test**

Run: `cargo test --test integration test_snapshot_history`
Expected: PASS

- [ ] **Step 3: Commit**

```bash
git add tests/integration/mod.rs
git commit -m "test(snapshot): add integration test for snapshot history with growth %"
```

---

### Task 10: Integration test — snapshot delta

**Files:**
- Modify: `tests/integration/mod.rs`

- [ ] **Step 1: Write the test**

Append to `tests/integration/mod.rs`:

```rust
#[test]
fn test_snapshot_delta() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    // Insert 2 snapshots directly with known breakdown
    let db_path = test_db_path(&dir);
    let conn = rusqlite::Connection::open(&db_path).unwrap();

    let b1 = serde_json::json!({
        "net_worth": 100000.0,
        "total_assets": 120000.0,
        "total_liabilities": 20000.0,
        "assets": {
            "bank_balances": [{"balance": 50000.0}],
            "gold": {"items": [], "total": 30000.0, "gold_rate_22k_per_gram": 7300.0},
            "properties": [{"value": 30000.0}],
            "fixed_deposits": [{"value": 10000.0}],
            "stocks": [],
            "mutual_funds": [],
            "ppf_accounts": []
        },
        "liabilities": [{"balance": 10000.0}],
        "loans": [{"balance": 10000.0}]
    });

    let b2 = serde_json::json!({
        "net_worth": 150000.0,
        "total_assets": 180000.0,
        "total_liabilities": 30000.0,
        "assets": {
            "bank_balances": [{"balance": 100000.0}],
            "gold": {"items": [], "total": 30000.0, "gold_rate_22k_per_gram": 7300.0},
            "properties": [{"value": 30000.0}],
            "fixed_deposits": [{"value": 20000.0}],
            "stocks": [],
            "mutual_funds": [],
            "ppf_accounts": []
        },
        "liabilities": [{"balance": 15000.0}],
        "loans": [{"balance": 15000.0}]
    });

    conn.execute(
        "INSERT INTO net_worth_snapshots (taken_at, total_assets, total_liabilities, net_worth, breakdown) \
         VALUES ('2025-06-01T10:00:00', 120000.0, 20000.0, 100000.0, ?1)",
        rusqlite::params![b1.to_string()],
    ).unwrap();

    conn.execute(
        "INSERT INTO net_worth_snapshots (taken_at, total_assets, total_liabilities, net_worth, breakdown) \
         VALUES ('2025-06-03T10:00:00', 180000.0, 30000.0, 150000.0, ?1)",
        rusqlite::params![b2.to_string()],
    ).unwrap();

    let mut cmd = dokfin(&dir);
    cmd.args(["snapshot", "delta", "1", "2", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());

    let delta: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(delta["deltas"]["net_worth"]["from"].as_f64().unwrap(), 100000.0);
    assert_eq!(delta["deltas"]["net_worth"]["to"].as_f64().unwrap(), 150000.0);
    assert_eq!(delta["deltas"]["net_worth"]["change"].as_f64().unwrap(), 50000.0);
    assert_eq!(delta["deltas"]["net_worth"]["change_pct"].as_f64().unwrap(), 50.0);
    assert_eq!(delta["deltas"]["total_assets"]["change"].as_f64().unwrap(), 60000.0);
    assert_eq!(delta["deltas"]["total_liabilities"]["change"].as_f64().unwrap(), 10000.0);
    assert_eq!(delta["deltas"]["fixed_deposits"]["change"].as_f64().unwrap(), 10000.0);
    assert_eq!(delta["deltas"]["gold"]["change"].as_f64().unwrap(), 0.0);
}
```

- [ ] **Step 2: Run test**

Run: `cargo test --test integration test_snapshot_delta`
Expected: PASS

- [ ] **Step 3: Commit**

```bash
git add tests/integration/mod.rs
git commit -m "test(snapshot): add integration test for snapshot delta comparison"
```

---

### Task 11: Integration test — snapshot delete

**Files:**
- Modify: `tests/integration/mod.rs`

- [ ] **Step 1: Write the test**

Append to `tests/integration/mod.rs`:

```rust
#[test]
fn test_snapshot_delete() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    // Take a snapshot
    let mut cmd = dokfin(&dir);
    cmd.args(["snapshot", "take", "--format", "json"]);
    let output = cmd.output().unwrap();
    let created: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let id = created["id"].as_i64().unwrap();

    // Delete it
    let mut cmd = dokfin(&dir);
    cmd.args(["snapshot", "delete", &id.to_string()]);
    cmd.assert().success()
        .stdout(predicate::str::contains(format!("Snapshot {} deleted", id)));

    // Verify it's gone
    let mut cmd = dokfin(&dir);
    cmd.args(["snapshot", "get", &id.to_string(), "--format", "json"]);
    cmd.assert().code(2); // NotFound
}

#[test]
fn test_snapshot_delete_not_found() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["snapshot", "delete", "99999"]);
    cmd.assert().code(2); // NotFound
}
```

- [ ] **Step 2: Run tests**

Run: `cargo test --test integration test_snapshot_delete`
Expected: PASS (both tests)

- [ ] **Step 3: Commit**

```bash
git add tests/integration/mod.rs
git commit -m "test(snapshot): add integration tests for snapshot delete"
```

---

### Task 12: Run full test suite and verify

**Files:**
- None

- [ ] **Step 1: Run all integration tests**

Run: `cargo test --test integration`
Expected: All 26 tests PASS (existing 14 + 12 new snapshot tests)

- [ ] **Step 2: Run the full project test suite**

Run: `cargo test`
Expected: All tests PASS

- [ ] **Step 3: Run lints**

Run: `cargo clippy -- -D warnings`
Expected: No warnings or errors

- [ ] **Step 4: Verify CLI works manually**

Run: `cargo run -- snapshot take --format json | head -20`
Expected: Displays a snapshot with `net_worth` field

Run: `cargo run -- snapshot list --format table`
Expected: Table with id, taken_at, label, net_worth columns

Run: `cargo run -- snapshot list --format json | jq '. | length'`
Expected: Count of snapshots taken

- [ ] **Step 5: Commit** (if any changes needed from linting)

```bash
git add -A
git commit -m "chore: finalize snapshot feature with lint fixes"
```
