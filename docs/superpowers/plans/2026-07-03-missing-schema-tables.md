# Missing Schema Tables Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add `budget_contributions`, `cross_book_refs`, and `asset_pledges` to `migrations/001_initial.sql` so fresh `config init` databases support budget contribute, pledge collateral, and cross-book listing without runtime SQL errors.

**Architecture:** Append idempotent `CREATE TABLE IF NOT EXISTS` DDL to the end of `migrations/001_initial.sql`, matching the column names already used in `src/cli/budget.rs`, `src/cli/portfolio.rs`, and `src/cli/ledger.rs`. Add three integration tests that exercise each path on an isolated temp DB.

**Tech Stack:** Rust, rusqlite, assert_cmd, tempfile.

---

### File structure

| File | Responsibility |
|------|----------------|
| `migrations/001_initial.sql` | Bootstrap DDL — append 3 tables |
| `tests/integration/mod.rs` | Integration tests via `dokfin` binary |
| `src/cli/budget.rs` | Already inserts into `budget_contributions` — no change if DDL matches |
| `src/cli/portfolio.rs` | Already inserts into `asset_pledges` — no change if DDL matches |
| `src/cli/ledger.rs` | Already selects from `cross_book_refs` — no change if DDL matches |

---

### Task 1: Add DDL for three missing tables

**Files:**
- Modify: `migrations/001_initial.sql` (append after `expense_split_lines` block)

- [ ] **Step 1: Append DDL**

Add to the end of `migrations/001_initial.sql`:

```sql
CREATE TABLE IF NOT EXISTS budget_contributions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    budget_id TEXT NOT NULL REFERENCES budgets(id),
    contributor TEXT NOT NULL,
    amount REAL NOT NULL,
    created_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS cross_book_refs (
    id TEXT PRIMARY KEY,
    from_book_id TEXT NOT NULL REFERENCES books(id),
    to_book_id TEXT NOT NULL REFERENCES books(id),
    from_entry_id INTEGER REFERENCES entries(id),
    to_entry_id INTEGER REFERENCES entries(id),
    amount REAL NOT NULL,
    narration TEXT,
    created_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS asset_pledges (
    id TEXT PRIMARY KEY,
    loan_id TEXT REFERENCES loans(id),
    asset_type TEXT NOT NULL,
    asset_id TEXT NOT NULL,
    description TEXT NOT NULL,
    status TEXT DEFAULT 'active' CHECK(status IN ('active','released')),
    created_at TEXT DEFAULT (datetime('now'))
);
```

- [ ] **Step 2: Verify migration applies**

Run: `cargo test test_config_init`
Expected: PASS (schema batch executes on init)

- [ ] **Step 3: Commit**

```bash
git add migrations/001_initial.sql
git commit -m "fix(schema): add budget_contributions, cross_book_refs, asset_pledges"
```

---

### Task 2: Test budget contribute on fresh DB

**Files:**
- Modify: `tests/integration/mod.rs`

- [ ] **Step 1: Write the failing test**

Add before the final `test_serve_exec_and_schema` test:

```rust
#[test]
fn test_budget_contribute_on_fresh_db() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    dokfin(&dir)
        .args([
            "budget", "create",
            "--id", "budget-wedding",
            "--name", "Priya Wedding",
            "--period-type", "event",
            "--total", "1500000",
            "--start-date", "2023-01-01",
        ])
        .assert()
        .success();

    dokfin(&dir)
        .args([
            "budget", "contribute",
            "--budget-id", "budget-wedding",
            "--contributor", "entity-bhupendra",
            "--amount", "1000000",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("Contribution recorded"));
}
```

- [ ] **Step 2: Run test to verify it fails (if DDL not yet applied)**

Run: `cargo test test_budget_contribute_on_fresh_db`
Expected before Task 1: FAIL with `no such table: budget_contributions`
Expected after Task 1: PASS

- [ ] **Step 3: Commit**

```bash
git add tests/integration/mod.rs
git commit -m "test(budget): cover contribute on fresh init DB"
```

---

### Task 3: Test asset pledge add/list on fresh DB

**Files:**
- Modify: `tests/integration/mod.rs`

- [ ] **Step 1: Write the failing test**

```rust
#[test]
fn test_asset_pledge_add_and_list() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    dokfin(&dir)
        .args([
            "entity", "create",
            "--id", "entity-test",
            "--name", "Test User",
            "--type", "individual",
        ])
        .assert()
        .success();

    let db_path = test_db_path(&dir);
    let conn = rusqlite::Connection::open(&db_path).unwrap();
    conn.execute(
        "INSERT INTO loans (id, entity_id, type, lender, principal, rate_pa, tenure_months, start_date, emi, remaining_principal, status) \
         VALUES ('loan-gold', 'entity-test', 'gold', 'BOB', 500000.0, 12.0, 24, '2024-01-01', 23500.0, 500000.0, 'active')",
        [],
    )
    .unwrap();

    dokfin(&dir)
        .args([
            "portfolio", "pledge", "add",
            "--loan-id", "loan-gold",
            "--asset-type", "gold",
            "--asset-id", "gold-bangles-120g",
            "--description", "Kokila wedding bangles pledged",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("Pledge pledge-"));

    let mut cmd = dokfin(&dir);
    cmd.args(["portfolio", "pledge", "list"]);
    cmd.assert().success();
    let stdout = String::from_utf8(cmd.output().unwrap().stdout).unwrap();
    let rows: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    assert_eq!(rows.as_array().unwrap().len(), 1);
    assert_eq!(rows[0]["asset_type"], "gold");
}
```

- [ ] **Step 2: Run test**

Run: `cargo test test_asset_pledge_add_and_list`
Expected after Task 1 DDL: PASS

- [ ] **Step 3: Commit**

```bash
git add tests/integration/mod.rs
git commit -m "test(portfolio): cover pledge add/list on fresh init DB"
```

---

### Task 4: Test cross-book list on fresh DB

**Files:**
- Modify: `tests/integration/mod.rs`

- [ ] **Step 1: Write the failing test**

```rust
#[test]
fn test_cross_book_list_empty() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    dokfin(&dir)
        .args(["ledger", "book", "create", "--id", "book-a", "--name", "Book A"])
        .assert()
        .success();
    dokfin(&dir)
        .args(["ledger", "book", "create", "--id", "book-b", "--name", "Book B"])
        .assert()
        .success();

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "entry", "cross-book"]);
    cmd.assert().success();
    let stdout = String::from_utf8(cmd.output().unwrap().stdout).unwrap();
    let rows: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    assert!(rows.as_array().unwrap().is_empty());
}
```

- [ ] **Step 2: Run test**

Run: `cargo test test_cross_book_list_empty`
Expected after Task 1 DDL: PASS

- [ ] **Step 3: Commit**

```bash
git add tests/integration/mod.rs
git commit -m "test(ledger): cover cross-book list on fresh init DB"
```

---

### Task 5: Full suite verification

- [ ] **Step 1: Run all integration tests**

Run: `cargo test`
Expected: all tests PASS (count increases by 3)

- [ ] **Step 2: Run clippy**

Run: `cargo clippy -- -D warnings`
Expected: no warnings

- [ ] **Step 3: Commit fixups if any**

```bash
git add -A
git commit -m "chore: clippy fixups for schema table tests"
```
