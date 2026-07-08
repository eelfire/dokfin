# Household Loops Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Enable the three core Gujarati household workflows in CLI + web: create expense splits (trip/wedding), record budget contributions (who paid for wedding), and create/manage chit funds (members + auctions).

**Architecture:** Extend Rust CLI + models first (TDD in `tests/integration/mod.rs`), then wire web configs/forms. Expense split uses equal-share default with `--member name:amount` overrides. Chit follows existing read model in `models/chit.rs`. Budget contribute already exists in CLI once schema plan lands.

**Tech Stack:** Rust, rusqlite, Svelte 5, assert_cmd.

**Prerequisites:**
- `2026-07-03-missing-schema-tables.md` (budget_contributions)
- `2026-07-03-web-first-hour.md` (EntitySelect for budget contribute form)

---

### File structure

| File | Responsibility |
|------|----------------|
| `src/models/expense_split.rs` | Add `create()` |
| `src/cli/expense.rs` | Add `Create` subcommand |
| `src/models/chit.rs` | Add `create`, `add_member`, `record_auction` |
| `src/cli/chit.rs` | Add write subcommands |
| `tests/integration/mod.rs` | Tests for expense create, chit lifecycle, budget contribute list |
| `web/src/lib/configs/expense.js` | Create form fields |
| `web/src/lib/configs/budget-contribute.js` | New page config |
| `web/src/lib/configs/chit.js` | Create chit form |
| `web/src/App.svelte` | Register `/budget-contribute` route |

---

### Task 1: Expense split create (model + CLI)

**Files:**
- Modify: `src/models/expense_split.rs`
- Modify: `src/cli/expense.rs`

- [ ] **Step 1: Write the failing test**

Add to `tests/integration/mod.rs`:

```rust
#[test]
fn test_expense_split_create_and_settle() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    dokfin(&dir)
        .args([
            "expense", "create",
            "--id", "split-goa",
            "--name", "Goa Trip",
            "--total", "12000",
            "--paid-by", "Jay",
            "--date", "2025-05-01",
            "--member", "Jay:4000",
            "--member", "Priya:4000",
            "--member", "Rina:4000",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("Expense split created"));

    let mut cmd = dokfin(&dir);
    cmd.args(["expense", "show", "split-goa", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());
    let lines: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(lines.len(), 3);

    dokfin(&dir)
        .args(["expense", "settle", "split-goa"])
        .assert()
        .success();
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test test_expense_split_create_and_settle`
Expected: FAIL (unknown subcommand `create`)

- [ ] **Step 3: Add create to model**

In `src/models/expense_split.rs`:

```rust
pub fn create(
    conn: &Connection,
    id: &str,
    name: &str,
    total_amount: f64,
    paid_by: &str,
    date: &str,
    members: &[(String, f64)],
) -> anyhow::Result<()> {
    conn.execute(
        "INSERT INTO expense_splits (id, name, total_amount, paid_by, date) VALUES (?1,?2,?3,?4,?5)",
        params![id, name, total_amount, paid_by, date],
    )?;
    for (member_name, share_amount) in members {
        conn.execute(
            "INSERT INTO expense_split_lines (split_id, member_name, share_amount) VALUES (?1,?2,?3)",
            params![id, member_name, share_amount],
        )?;
    }
    Ok(())
}
```

- [ ] **Step 4: Add CLI subcommand**

In `src/cli/expense.rs`, add to enum:

```rust
    #[command(about = "Create an expense split")]
    Create(ExpenseCreateArgs),
```

Add struct:

```rust
#[derive(Args)]
pub struct ExpenseCreateArgs {
    #[arg(long)]
    pub id: String,
    #[arg(long)]
    pub name: String,
    #[arg(long)]
    pub total: f64,
    #[arg(long = "paid-by")]
    pub paid_by: String,
    #[arg(long)]
    pub date: String,
    #[arg(long = "member")]
    pub members: Vec<String>,
}
```

In `run`, add match arm:

```rust
        ExpenseSubCmd::Create(args) => {
            let mut parsed = Vec::new();
            for m in &args.members {
                let (name, amt) = m.split_once(':').ok_or_else(|| anyhow::anyhow!("member must be name:amount"))?;
                parsed.push((name.to_string(), amt.parse::<f64>()?));
            }
            models::expense_split::create(conn, &args.id, &args.name, args.total, &args.paid_by, &args.date, &parsed)?;
            format.write_message(out, "Expense split created")?;
        }
```

- [ ] **Step 5: Run test**

Run: `cargo test test_expense_split_create_and_settle`
Expected: PASS

- [ ] **Step 6: Commit**

```bash
git add src/models/expense_split.rs src/cli/expense.rs tests/integration/mod.rs
git commit -m "feat(expense): add create split with member lines"
```

---

### Task 2: Chit fund write paths (model + CLI)

**Files:**
- Modify: `src/models/chit.rs`
- Modify: `src/cli/chit.rs`

- [ ] **Step 1: Write the failing test**

```rust
#[test]
fn test_chit_create_member_auction() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    dokfin(&dir)
        .args([
            "chit", "create",
            "--id", "chit-shah",
            "--name", "Shah Chit",
            "--monthly-amount", "5000",
            "--total-members", "20",
            "--total-months", "20",
            "--start-date", "2024-01-01",
        ])
        .assert()
        .success();

    dokfin(&dir)
        .args([
            "chit", "add-member", "chit-shah",
            "--name", "Bhupendra",
            "--contribution", "5000",
        ])
        .assert()
        .success();

    dokfin(&dir)
        .args([
            "chit", "auction", "chit-shah",
            "--month", "1",
            "--winner", "Vipul",
            "--bid", "45000",
            "--dividend", "250",
        ])
        .assert()
        .success();

    let mut cmd = dokfin(&dir);
    cmd.args(["chit", "auctions", "chit-shah", "--format", "json"]);
    let output = cmd.output().unwrap();
    let auctions: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(auctions.len(), 1);
    assert_eq!(auctions[0]["winner_name"], "Vipul");
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test test_chit_create_member_auction`
Expected: FAIL (unknown subcommand `create`)

- [ ] **Step 3: Add model functions**

In `src/models/chit.rs`:

```rust
pub fn create(conn: &Connection, fund: &ChitFund) -> anyhow::Result<()> {
    conn.execute(
        "INSERT INTO chit_funds (id, entity_id, name, monthly_amount, total_members, total_months, start_date, end_date) \
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
        params![fund.id, fund.entity_id, fund.name, fund.monthly_amount, fund.total_members, fund.total_months, fund.start_date, fund.end_date],
    )?;
    Ok(())
}

pub fn add_member(conn: &Connection, chit_id: &str, member_name: &str, monthly_contribution: f64) -> anyhow::Result<()> {
    conn.execute(
        "INSERT INTO chit_members (chit_id, member_name, monthly_contribution) VALUES (?1,?2,?3)",
        params![chit_id, member_name, monthly_contribution],
    )?;
    Ok(())
}

pub fn record_auction(conn: &Connection, chit_id: &str, month: i64, winner_name: &str, bid_amount: f64, dividend_per_member: f64) -> anyhow::Result<()> {
    conn.execute(
        "INSERT INTO chit_auctions (chit_id, month, winner_name, bid_amount, dividend_per_member) VALUES (?1,?2,?3,?4,?5)",
        params![chit_id, month, winner_name, bid_amount, dividend_per_member],
    )?;
    Ok(())
}
```

- [ ] **Step 4: Add CLI subcommands**

In to `ChitSubCmd` in `src/cli/chit.rs`:

```rust
    #[command(about = "Create a chit fund")]
    Create(ChitCreateArgs),
    #[command(about = "Add member to chit fund")]
    AddMember(ChitAddMemberArgs),
    #[command(about = "Record chit auction")]
    Auction(ChitAuctionArgs),
```

Add arg structs and match arms calling model functions. Example `ChitCreateArgs`:

```rust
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
```

- [ ] **Step 5: Run test**

Run: `cargo test test_chit_create_member_auction`
Expected: PASS

- [ ] **Step 6: Commit**

```bash
git add src/models/chit.rs src/cli/chit.rs tests/integration/mod.rs
git commit -m "feat(chit): add create, add-member, and auction commands"
```

---

### Task 3: Budget contribute summary (CLI list)

**Files:**
- Modify: `src/cli/budget.rs`

- [ ] **Step 1: Write the failing test**

```rust
#[test]
fn test_budget_contribute_summary() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    dokfin(&dir)
        .args([
            "budget", "create",
            "--id", "budget-wedding",
            "--name", "Wedding",
            "--period-type", "event",
            "--total", "1500000",
            "--start-date", "2023-01-01",
        ])
        .assert()
        .success();

    for (who, amt) in [("entity-bhupendra", "1000000"), ("entity-vipul", "350000")] {
        dokfin(&dir)
            .args([
                "budget", "contribute",
                "--budget-id", "budget-wedding",
                "--contributor", who,
                "--amount", amt,
            ])
            .assert()
            .success();
    }

    let mut cmd = dokfin(&dir);
    cmd.args(["budget", "contributions", "budget-wedding", "--format", "json"]);
    cmd.assert().success();
    let rows: Vec<serde_json::Value> = serde_json::from_slice(&cmd.output().unwrap().stdout).unwrap();
    assert_eq!(rows.len(), 2);
    let total: f64 = rows.iter().filter_map(|r| r["amount"].as_f64()).sum();
    assert_eq!(total, 1350000.0);
}
```

- [ ] **Step 2: Add Contributions subcommand**

In `BudgetSubCmd`:

```rust
    #[command(about = "List contributions for a budget")]
    Contributions(BudgetContributionsArgs),
```

```rust
#[derive(Args)]
pub struct BudgetContributionsArgs {
    pub budget_id: String,
}
```

Match arm:

```rust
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
```

- [ ] **Step 3: Run test**

Run: `cargo test test_budget_contribute_summary`
Expected: PASS

- [ ] **Step 4: Commit**

```bash
git add src/cli/budget.rs tests/integration/mod.rs
git commit -m "feat(budget): list contributions by budget"
```

---

### Task 4: Web — expense create form

**Files:**
- Modify: `web/src/lib/configs/expense.js`

- [ ] **Step 1: Add create form fields**

Replace empty `fields: []` in `expense.js`:

```javascript
  createCommand: ['expense', 'create'],
  fields: [
    { name: 'id', labelKey: 'expense.field.id', type: 'text', required: true },
    { name: 'name', labelKey: 'expense.field.name', type: 'text', required: true },
    { name: 'total', labelKey: 'expense.field.total', type: 'number', required: true },
    { name: 'paid_by', labelKey: 'expense.field.paid_by', type: 'text', required: true },
    { name: 'date', labelKey: 'expense.field.date', type: 'date', required: true },
    { name: 'members', labelKey: 'expense.field.members', type: 'text', required: true,
      hintKey: 'expense.field.members_hint' },
  ],
```

Note: `DomainPage` passes `--members` as single string; user enters `Jay:4000,Priya:4000,Rina:4000`. Extend `submit()` in DomainPage to split comma lists for fields named `members`:

```javascript
      if (f.name === 'members' && v.includes(',')) {
        for (const part of v.split(',')) args.push('--member', part.trim())
        continue
      }
```

Add locale keys in `en.json`:

```json
  "expense.field.id": "Split ID",
  "expense.field.name": "Description",
  "expense.field.total": "Total amount",
  "expense.field.paid_by": "Paid by",
  "expense.field.date": "Date",
  "expense.field.members": "Members (name:amount,...)",
  "expense.field.members_hint": "Example: Jay:4000,Priya:4000,Rina:4000"
```

- [ ] **Step 2: Commit**

```bash
git add web/src/lib/configs/expense.js web/src/lib/DomainPage.svelte web/src/locales/
git commit -m "feat(web): expense split create form"
```

---

### Task 5: Web — budget contribute page

**Files:**
- Create: `web/src/lib/configs/budget-contribute.js`
- Modify: `web/src/App.svelte`

- [ ] **Step 1: Create config**

```javascript
import { HandCoins } from 'lucide-svelte'

export default {
  icon: HandCoins,
  titleKey: 'budget_contribute.title',
  createCommand: ['budget', 'contribute'],
  fields: [
    { name: 'budget_id', labelKey: 'budget_contribute.field.budget_id', type: 'text', required: true },
    { name: 'contributor', labelKey: 'budget_contribute.field.contributor', type: 'entity', required: true },
    { name: 'amount', labelKey: 'budget_contribute.field.amount', type: 'number', required: true },
  ],
}
```

Register in `App.svelte` pages and nav under `group.planning`.

Add locale keys for title and fields.

In `DomainPage.svelte`, guard `refresh()` when no list command:

```javascript
  async function refresh() {
    if (!config.listCommand) {
      rows = []
      columns = []
      return
    }
```

- [ ] **Step 2: Commit**

```bash
git add web/src/lib/configs/budget-contribute.js web/src/App.svelte web/src/locales/
git commit -m "feat(web): budget contribution form"
```

---

### Task 6: Web — chit create form

**Files:**
- Modify: `web/src/lib/configs/chit.js`

- [ ] **Step 1: Add create fields**

```javascript
  createCommand: ['chit', 'create'],
  fields: [
    { name: 'id', labelKey: 'chit.field.id', type: 'text', required: true },
    { name: 'name', labelKey: 'chit.field.name', type: 'text', required: true },
    { name: 'monthly_amount', labelKey: 'chit.field.monthly_amount', type: 'number', required: true },
    { name: 'total_members', labelKey: 'chit.field.total_members', type: 'number', required: true },
    { name: 'total_months', labelKey: 'chit.field.total_months', type: 'number', required: true },
    { name: 'start_date', labelKey: 'chit.field.start_date', type: 'date', required: true },
    { name: 'entity_id', labelKey: 'chit.field.entity_id', type: 'entity' },
  ],
```

Add matching locale keys.

- [ ] **Step 2: Commit**

```bash
git add web/src/lib/configs/chit.js web/src/locales/
git commit -m "feat(web): chit fund create form"
```

---

### Task 7: Full verification

- [ ] **Step 1: Run Rust integration tests**

Run: `cargo test`
Expected: all PASS (3+ new tests)

- [ ] **Step 2: Build web**

Run: `cd web && bun run build`
Expected: SUCCESS

- [ ] **Step 3: Manual QA with demo DB**

```bash
cargo run -- -D /tmp/demo.db config seed-demo --force
make serve
```

Verify in browser:
- Create expense split on `/expense`
- Record budget contribution on `/budget-contribute`
- Create chit on `/chit`, view members on `/chit-detail?id=...`

- [ ] **Step 4: Commit fixups**

```bash
git add -A
git commit -m "chore: household loops QA fixups"
```
