# CRUD Phase 1 — Master Data Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add real Update and Delete to the 8 master-data domains (`entity`, `family`, `budget`, `goal`, `chit`, `holding`, `ledger account`, `ledger book`) — in the Rust CLI/model layer and in the generic `DomainPage.svelte` web UI that drives their pages — so records created by mistake can actually be fixed or removed, both from the CLI and the browser.

**Architecture:** Delete is a soft delete: a new nullable `archived_at TEXT` column on each of the 8 tables, set by a new `delete` subcommand, filtered out of every existing `get`/`list` query. Update is a `COALESCE`-based partial update: a new `update <id> [--field ...]` subcommand per domain where unset flags leave the existing value untouched. On the frontend, `DomainPage.svelte`'s existing always-visible create-form is reused for editing (no new modal/sheet) — tapping a row prefills the form and switches its Save/Delete behavior.

**Tech Stack:** Rust (clap, rusqlite), Svelte 5 (runes), no new dependencies.

## Global Constraints

- No migration framework in this codebase — schema changes are hand-edited directly into `migrations/001_initial.sql` (see `CLAUDE.md`). `CREATE TABLE IF NOT EXISTS` alone does not add columns to tables that already exist in a live `~/.dokfin/dokfin.db`; this plan's Task 1 adds an explicit idempotent `ALTER TABLE` step to `core::db::initialize`.
- All integration tests live in the single binary target `tests/integration/mod.rs` (see `CLAUDE.md`) — no per-feature test files. Every new test in this plan is appended there.
- Every command supports `-f/--format json|csv|table` via `core::output::OutputFormat`; always use `format.write_message`/`write`/`write_single`, never raw `println!`.
- Domain errors go through `core::errors::DokfinError`; `NotFound` maps to process exit code 2 (see `CLAUDE.md`). Every `update`/`delete` in this plan returns `DokfinError::NotFound` when 0 rows are affected.
- `ledger entry`/`entry_lines` (journal entries) are explicitly out of scope — append-only by design, untouched by this plan.
- Web project (`web/`) has no test runner configured (`web/package.json` has no test script) — frontend tasks are verified manually via `npm run dev` in a browser, per `CLAUDE.md`'s guidance to actually exercise UI changes rather than only type-check them.

---

## Task 1: Schema migration — `archived_at` soft-delete column

**Files:**
- Modify: `migrations/001_initial.sql` (8 `CREATE TABLE` statements: `entities`, `family_members`, `budgets`, `goals`, `chit_funds`, `holdings`, `accounts`, `books`)
- Modify: `src/core/db.rs`

**Interfaces:**
- Produces: every row in the 8 tables above now has a `archived_at TEXT` column (`NULL` = active, non-`NULL` = soft-deleted). All later tasks in this plan read/write it directly via raw SQL — no shared Rust helper is introduced (8 domains, but each domain's `update`/`delete` already needs domain-specific `SET`/`WHERE` clauses, so a generic "soft delete a row" function would only save one line per call site — not worth a new abstraction for that).

- [ ] **Step 1: Add `archived_at` to the 8 `CREATE TABLE` statements**

In `migrations/001_initial.sql`, add `archived_at TEXT,` immediately before the `created_at` line in each of these 8 tables (leave every other table untouched):

```sql
CREATE TABLE IF NOT EXISTS entities (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    type TEXT NOT NULL CHECK(type IN ('individual','huf','company','trust')),
    pan TEXT,
    aadhaar TEXT,
    dob TEXT,
    status TEXT DEFAULT 'active' CHECK(status IN ('active','deceased','dissolved','dormant')),
    dod TEXT,
    parent_entity_id TEXT REFERENCES entities(id),
    archived_at TEXT,
    created_at TEXT DEFAULT (datetime('now'))
);
```

```sql
CREATE TABLE IF NOT EXISTS books (
    id TEXT PRIMARY KEY,
    entity_id TEXT REFERENCES entities(id),
    name TEXT NOT NULL,
    currency TEXT DEFAULT 'INR',
    fiscal_year_start TEXT DEFAULT '04-01',
    archived_at TEXT,
    created_at TEXT DEFAULT (datetime('now'))
);
```

```sql
CREATE TABLE IF NOT EXISTS accounts (
    id TEXT PRIMARY KEY,
    book_id TEXT NOT NULL REFERENCES books(id),
    name TEXT NOT NULL,
    type TEXT NOT NULL CHECK(type IN ('asset','liability','income','expense','equity')),
    parent_id TEXT REFERENCES accounts(id),
    meta_json TEXT,
    archived_at TEXT,
    created_at TEXT DEFAULT (datetime('now'))
);
```

```sql
CREATE TABLE IF NOT EXISTS holdings (
    id TEXT PRIMARY KEY,
    entity_id TEXT REFERENCES entities(id),
    type TEXT NOT NULL CHECK(type IN ('stock','mf','fd','ppf','nps','bond','crypto','esop','chit','sgb')),
    symbol TEXT,
    name TEXT NOT NULL,
    quantity REAL,
    avg_price REAL,
    buy_date TEXT,
    broker TEXT,
    owner_entity_id TEXT REFERENCES entities(id),
    ownership_type TEXT DEFAULT 'sole' CHECK(ownership_type IN ('sole','joint','huf')),
    joint_owners_json TEXT,
    goal_id TEXT,
    archived_at TEXT,
    created_at TEXT DEFAULT (datetime('now'))
);
```

```sql
CREATE TABLE IF NOT EXISTS family_members (
    id TEXT PRIMARY KEY,
    entity_id TEXT REFERENCES entities(id),
    name TEXT NOT NULL,
    pan TEXT,
    dob TEXT,
    relation TEXT NOT NULL,
    status TEXT DEFAULT 'active' CHECK(status IN ('active','deceased','moved_out')),
    archived_at TEXT,
    created_at TEXT DEFAULT (datetime('now'))
);
```

```sql
CREATE TABLE IF NOT EXISTS budgets (
    id TEXT PRIMARY KEY,
    entity_id TEXT REFERENCES entities(id),
    name TEXT NOT NULL,
    period_type TEXT NOT NULL CHECK(period_type IN ('monthly','yearly','event','festival','custom')),
    total_limit REAL NOT NULL,
    start_date TEXT NOT NULL,
    end_date TEXT,
    template TEXT,
    archived_at TEXT,
    created_at TEXT DEFAULT (datetime('now'))
);
```

```sql
CREATE TABLE IF NOT EXISTS goals (
    id TEXT PRIMARY KEY,
    entity_id TEXT REFERENCES entities(id),
    name TEXT NOT NULL,
    target_amount REAL NOT NULL,
    current_amount REAL DEFAULT 0,
    target_date TEXT NOT NULL,
    status TEXT DEFAULT 'active' CHECK(status IN ('active','achieved','cancelled')),
    archived_at TEXT,
    created_at TEXT DEFAULT (datetime('now'))
);
```

```sql
CREATE TABLE IF NOT EXISTS chit_funds (
    id TEXT PRIMARY KEY,
    entity_id TEXT REFERENCES entities(id),
    name TEXT NOT NULL,
    monthly_amount REAL NOT NULL,
    total_members INTEGER NOT NULL,
    total_months INTEGER NOT NULL,
    start_date TEXT NOT NULL,
    end_date TEXT,
    archived_at TEXT,
    created_at TEXT DEFAULT (datetime('now'))
);
```

- [ ] **Step 2: Make `core::db::initialize` migrate existing databases too**

Replace the full contents of `src/core/db.rs` with:

```rust
use anyhow::Context;
use rusqlite::Connection;

pub const SCHEMA: &str = include_str!("../../migrations/001_initial.sql");

const ARCHIVABLE_TABLES: &[&str] =
    &["entities", "family_members", "budgets", "goals", "chit_funds", "holdings", "accounts", "books"];

pub fn initialize(conn: &Connection) -> anyhow::Result<()> {
    conn.execute_batch(SCHEMA).context("Failed to run database migrations")?;

    // ponytail: no migration framework in this project (see CLAUDE.md) — CREATE TABLE IF NOT
    // EXISTS above only helps a brand-new database. A database that already has these tables
    // (the normal case) needs the column added explicitly. SQLite has no ADD COLUMN IF NOT
    // EXISTS, so we just retry and swallow the one expected error instead of tracking a schema
    // version number — add when a second column needs the same treatment.
    for table in ARCHIVABLE_TABLES {
        let sql = format!("ALTER TABLE {table} ADD COLUMN archived_at TEXT");
        if let Err(e) = conn.execute(&sql, []) {
            if !e.to_string().contains("duplicate column name") {
                return Err(e).context(format!("Failed to migrate {table}.archived_at"));
            }
        }
    }

    Ok(())
}
```

- [ ] **Step 3: Verify the full existing suite still passes**

Run: `cargo test 2>&1 | tail -20`
Expected: `test result: ok.` — every pre-existing test still passes. (Every test in the suite runs at least two CLI commands against the same on-disk db, e.g. `config init` then `entity create` — so this already exercises `initialize()` running twice against a live database, which is exactly the path the `ALTER TABLE` idempotency guard protects. If that guard were broken, this step would fail here, not later.)

- [ ] **Step 4: Commit**

```bash
git add migrations/001_initial.sql src/core/db.rs
git commit -m "$(cat <<'EOF'
feat(schema): add archived_at soft-delete column to master-data tables

EOF
)"
```

---

## Task 2: `entity update` / `entity delete`

**Files:**
- Modify: `src/models/entity.rs`
- Modify: `src/cli/entity.rs`
- Test: `tests/integration/mod.rs`

**Interfaces:**
- Consumes: `DokfinError::NotFound` (`src/core/errors.rs`, already in scope in `models/entity.rs`).
- Produces: `models::entity::update(conn, id: &str, name: Option<&str>, entity_type: Option<&str>, pan: Option<&str>, aadhaar: Option<&str>, dob: Option<&str>, parent_entity_id: Option<&str>) -> anyhow::Result<()>` and `models::entity::delete(conn, id: &str) -> anyhow::Result<()>`. CLI: `dokfin entity update <id> [--name] [--type] [--pan] [--aadhaar] [--dob] [--parent-entity-id]`, `dokfin entity delete <id>`.

- [ ] **Step 1: Write the failing tests**

Append to `tests/integration/mod.rs` (after `test_entity_create_duplicate_fails`):

```rust
#[test]
fn test_entity_update() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["entity", "create", "--id", "e1", "--name", "One", "--type", "individual"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["entity", "update", "e1", "--name", "One Updated", "--pan", "ABCDE1234F"]);
    cmd.assert().success()
        .stdout(predicate::str::contains("updated"));

    let mut cmd = dokfin(&dir);
    cmd.args(["entity", "get", "e1", "--format", "json"]);
    let output = cmd.output().unwrap();
    let entity: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(entity["name"], "One Updated");
    assert_eq!(entity["pan"], "ABCDE1234F");
    // untouched field survives a partial update
    assert_eq!(entity["type"], "individual");
}

#[test]
fn test_entity_update_not_found() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["entity", "update", "missing", "--name", "X"]);
    cmd.assert().code(2);
}

#[test]
fn test_entity_delete() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["entity", "create", "--id", "e1", "--name", "One", "--type", "individual"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["entity", "delete", "e1"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["entity", "list", "--format", "json"]);
    let output = cmd.output().unwrap();
    let entities: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(entities.len(), 0);

    let mut cmd = dokfin(&dir);
    cmd.args(["entity", "get", "e1"]);
    cmd.assert().code(2);
}

#[test]
fn test_entity_delete_not_found() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["entity", "delete", "missing"]);
    cmd.assert().code(2);
}
```

- [ ] **Step 2: Run to verify failure**

Run: `cargo test test_entity_update test_entity_delete -- --test-threads=1`
Expected: FAIL — `entity update`/`entity delete` are not recognized subcommands yet (clap usage error, non-zero exit, `.success()`/`.code(2)` assertions don't match).

- [ ] **Step 3: Implement**

In `src/models/entity.rs`, change the `get`, `list`, and `list_by_type` queries to exclude archived rows, and add `update`/`delete`:

```rust
pub fn get(conn: &Connection, id: &str) -> anyhow::Result<Entity> {
    conn.query_row(
        "SELECT id, name, type, pan, aadhaar, dob, status, dod, parent_entity_id, created_at \
         FROM entities WHERE id = ?1 AND archived_at IS NULL",
        params![id],
        |row| {
            Ok(Entity {
                id: row.get(0)?,
                name: row.get(1)?,
                entity_type: row.get(2)?,
                pan: row.get(3)?,
                aadhaar: row.get(4)?,
                dob: row.get(5)?,
                status: row.get(6)?,
                dod: row.get(7)?,
                parent_entity_id: row.get(8)?,
                created_at: row.get(9)?,
            })
        },
    )
    .map_err(|_| DokfinError::NotFound(format!("Entity '{id}' not found")).into())
}

pub fn list(conn: &Connection) -> anyhow::Result<Vec<Entity>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, type, pan, aadhaar, dob, status, dod, parent_entity_id, created_at \
         FROM entities WHERE archived_at IS NULL ORDER BY type, name",
    )?;

    let rows = stmt.query_map([], |row| {
        Ok(Entity {
            id: row.get(0)?,
            name: row.get(1)?,
            entity_type: row.get(2)?,
            pan: row.get(3)?,
            aadhaar: row.get(4)?,
            dob: row.get(5)?,
            status: row.get(6)?,
            dod: row.get(7)?,
            parent_entity_id: row.get(8)?,
            created_at: row.get(9)?,
        })
    })?;

    let mut result = Vec::new();
    for row in rows {
        result.push(row?);
    }
    Ok(result)
}

pub fn list_by_type(conn: &Connection, entity_type: &str) -> anyhow::Result<Vec<Entity>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, type, pan, aadhaar, dob, status, dod, parent_entity_id, created_at \
         FROM entities WHERE type = ?1 AND archived_at IS NULL ORDER BY name",
    )?;

    let rows = stmt.query_map(params![entity_type], |row| {
        Ok(Entity {
            id: row.get(0)?,
            name: row.get(1)?,
            entity_type: row.get(2)?,
            pan: row.get(3)?,
            aadhaar: row.get(4)?,
            dob: row.get(5)?,
            status: row.get(6)?,
            dod: row.get(7)?,
            parent_entity_id: row.get(8)?,
            created_at: row.get(9)?,
        })
    })?;

    let mut result = Vec::new();
    for row in rows {
        result.push(row?);
    }
    Ok(result)
}

pub fn update(
    conn: &Connection,
    id: &str,
    name: Option<&str>,
    entity_type: Option<&str>,
    pan: Option<&str>,
    aadhaar: Option<&str>,
    dob: Option<&str>,
    parent_entity_id: Option<&str>,
) -> anyhow::Result<()> {
    let updated = conn.execute(
        "UPDATE entities SET \
         name = COALESCE(?1, name), \
         type = COALESCE(?2, type), \
         pan = COALESCE(?3, pan), \
         aadhaar = COALESCE(?4, aadhaar), \
         dob = COALESCE(?5, dob), \
         parent_entity_id = COALESCE(?6, parent_entity_id) \
         WHERE id = ?7 AND archived_at IS NULL",
        params![name, entity_type, pan, aadhaar, dob, parent_entity_id, id],
    )?;

    if updated == 0 {
        return Err(DokfinError::NotFound(format!("Entity '{id}' not found")).into());
    }
    Ok(())
}

pub fn delete(conn: &Connection, id: &str) -> anyhow::Result<()> {
    let updated = conn.execute(
        "UPDATE entities SET archived_at = datetime('now') WHERE id = ?1 AND archived_at IS NULL",
        params![id],
    )?;

    if updated == 0 {
        return Err(DokfinError::NotFound(format!("Entity '{id}' not found")).into());
    }
    Ok(())
}
```

(Leave `create`, `update_status`, `add_member`, `list_members` untouched.)

In `src/cli/entity.rs`, add two variants to `EntitySubCmd` (after `Status`):

```rust
    #[command(about = "Update entity fields")]
    Update(EntityUpdateArgs),

    #[command(about = "Delete an entity")]
    Delete(EntityDeleteArgs),
```

Add the arg structs (after `EntityStatusArgs`):

```rust
#[derive(Args)]
pub struct EntityUpdateArgs {
    pub id: String,

    #[arg(long)]
    pub name: Option<String>,

    #[arg(long)]
    pub r#type: Option<String>,

    #[arg(long)]
    pub pan: Option<String>,

    #[arg(long)]
    pub aadhaar: Option<String>,

    #[arg(long)]
    pub dob: Option<String>,

    #[arg(long)]
    pub parent_entity_id: Option<String>,
}

#[derive(Args)]
pub struct EntityDeleteArgs {
    pub id: String,
}
```

Add two arms to the `match cmd` in `run` (after the `Status` arm):

```rust
        EntitySubCmd::Update(args) => {
            models::entity::update(
                conn,
                &args.id,
                args.name.as_deref(),
                args.r#type.as_deref(),
                args.pan.as_deref(),
                args.aadhaar.as_deref(),
                args.dob.as_deref(),
                args.parent_entity_id.as_deref(),
            )?;
            format.write_message(out, "Entity updated successfully")?;
        }
        EntitySubCmd::Delete(args) => {
            models::entity::delete(conn, &args.id)?;
            format.write_message(out, "Entity deleted successfully")?;
        }
```

- [ ] **Step 4: Run to verify pass**

Run: `cargo test test_entity_ -- --test-threads=1`
Expected: `test result: ok.` for all `test_entity_*` tests.

- [ ] **Step 5: Commit**

```bash
git add src/models/entity.rs src/cli/entity.rs tests/integration/mod.rs
git commit -m "$(cat <<'EOF'
feat(entity): add update and delete commands

EOF
)"
```

---

## Task 3: `family update` / `family delete`

**Files:**
- Modify: `src/models/family.rs`
- Modify: `src/cli/family.rs`
- Test: `tests/integration/mod.rs`

**Interfaces:**
- Produces: `models::family::update(conn, id: &str, name: Option<&str>, entity_id: Option<&str>, pan: Option<&str>, dob: Option<&str>, relation: Option<&str>) -> anyhow::Result<()>`, `models::family::delete(conn, id: &str) -> anyhow::Result<()>`. CLI: `dokfin family update <id> [--name] [--entity-id] [--pan] [--dob] [--relation]`, `dokfin family delete <id>`.

- [ ] **Step 1: Write the failing tests**

Append to `tests/integration/mod.rs` (after `test_family_member_create_and_list`):

```rust
#[test]
fn test_family_update() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["family", "create", "--id", "f1", "--name", "Kid", "--relation", "son"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["family", "update", "f1", "--name", "Kid Updated", "--relation", "daughter"]);
    cmd.assert().success()
        .stdout(predicate::str::contains("updated"));

    let mut cmd = dokfin(&dir);
    cmd.args(["family", "get", "f1", "--format", "json"]);
    let output = cmd.output().unwrap();
    let member: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(member["name"], "Kid Updated");
    assert_eq!(member["relation"], "daughter");
}

#[test]
fn test_family_update_not_found() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["family", "update", "missing", "--name", "X"]);
    cmd.assert().code(2);
}

#[test]
fn test_family_delete() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["family", "create", "--id", "f1", "--name", "Kid", "--relation", "son"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["family", "delete", "f1"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["family", "list", "--format", "json"]);
    let output = cmd.output().unwrap();
    let members: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(members.len(), 0);

    let mut cmd = dokfin(&dir);
    cmd.args(["family", "get", "f1"]);
    cmd.assert().code(2);
}

#[test]
fn test_family_delete_not_found() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["family", "delete", "missing"]);
    cmd.assert().code(2);
}
```

- [ ] **Step 2: Run to verify failure**

Run: `cargo test test_family_update test_family_delete -- --test-threads=1`
Expected: FAIL — subcommands don't exist yet.

- [ ] **Step 3: Implement**

In `src/models/family.rs`, update `get` and `list_all` to exclude archived rows, and add `update`/`delete`:

```rust
pub fn get(conn: &Connection, id: &str) -> anyhow::Result<FamilyMember> {
    conn.query_row(
        "SELECT id, entity_id, name, pan, dob, relation, status, created_at \
         FROM family_members WHERE id = ?1 AND archived_at IS NULL",
        params![id],
        |row| {
            Ok(FamilyMember {
                id: row.get(0)?,
                entity_id: row.get(1)?,
                name: row.get(2)?,
                pan: row.get(3)?,
                dob: row.get(4)?,
                relation: row.get(5)?,
                status: row.get(6)?,
                created_at: row.get(7)?,
            })
        },
    )
    .map_err(|_| DokfinError::NotFound(format!("Family member '{id}' not found")).into())
}

pub fn list_all(conn: &Connection) -> anyhow::Result<Vec<FamilyMember>> {
    let mut stmt = conn.prepare(
        "SELECT id, entity_id, name, pan, dob, relation, status, created_at \
         FROM family_members WHERE archived_at IS NULL ORDER BY name",
    )?;

    let rows = stmt.query_map([], |row| {
        Ok(FamilyMember {
            id: row.get(0)?,
            entity_id: row.get(1)?,
            name: row.get(2)?,
            pan: row.get(3)?,
            dob: row.get(4)?,
            relation: row.get(5)?,
            status: row.get(6)?,
            created_at: row.get(7)?,
        })
    })?;

    let mut result = Vec::new();
    for row in rows {
        result.push(row?);
    }
    Ok(result)
}

pub fn update(
    conn: &Connection,
    id: &str,
    name: Option<&str>,
    entity_id: Option<&str>,
    pan: Option<&str>,
    dob: Option<&str>,
    relation: Option<&str>,
) -> anyhow::Result<()> {
    let updated = conn.execute(
        "UPDATE family_members SET \
         name = COALESCE(?1, name), \
         entity_id = COALESCE(?2, entity_id), \
         pan = COALESCE(?3, pan), \
         dob = COALESCE(?4, dob), \
         relation = COALESCE(?5, relation) \
         WHERE id = ?6 AND archived_at IS NULL",
        params![name, entity_id, pan, dob, relation, id],
    )?;

    if updated == 0 {
        return Err(DokfinError::NotFound(format!("Family member '{id}' not found")).into());
    }
    Ok(())
}

pub fn delete(conn: &Connection, id: &str) -> anyhow::Result<()> {
    let updated = conn.execute(
        "UPDATE family_members SET archived_at = datetime('now') WHERE id = ?1 AND archived_at IS NULL",
        params![id],
    )?;

    if updated == 0 {
        return Err(DokfinError::NotFound(format!("Family member '{id}' not found")).into());
    }
    Ok(())
}
```

In `src/cli/family.rs`, add to `FamilySubCmd` (after `Status`):

```rust
    #[command(about = "Update family member fields")]
    Update(FamilyUpdateArgs),

    #[command(about = "Delete a family member")]
    Delete(FamilyDeleteArgs),
```

Add arg structs (after `FamilyStatusArgs`):

```rust
#[derive(Args)]
pub struct FamilyUpdateArgs {
    pub id: String,

    #[arg(long)]
    pub name: Option<String>,

    #[arg(long)]
    pub entity_id: Option<String>,

    #[arg(long)]
    pub pan: Option<String>,

    #[arg(long)]
    pub dob: Option<String>,

    #[arg(long)]
    pub relation: Option<String>,
}

#[derive(Args)]
pub struct FamilyDeleteArgs {
    pub id: String,
}
```

Add arms to `run` (after `Status`):

```rust
        FamilySubCmd::Update(args) => {
            models::family::update(
                conn,
                &args.id,
                args.name.as_deref(),
                args.entity_id.as_deref(),
                args.pan.as_deref(),
                args.dob.as_deref(),
                args.relation.as_deref(),
            )?;
            format.write_message(out, "Family member updated successfully")?;
        }
        FamilySubCmd::Delete(args) => {
            models::family::delete(conn, &args.id)?;
            format.write_message(out, "Family member deleted successfully")?;
        }
```

- [ ] **Step 4: Run to verify pass**

Run: `cargo test test_family_ -- --test-threads=1`
Expected: `test result: ok.`

- [ ] **Step 5: Commit**

```bash
git add src/models/family.rs src/cli/family.rs tests/integration/mod.rs
git commit -m "$(cat <<'EOF'
feat(family): add update and delete commands

EOF
)"
```

---

## Task 4: `budget update` / `budget delete`

`budget create` is inline SQL directly in `src/cli/budget.rs` (no `models::budget::create` exists) — this task follows that same existing pattern rather than introducing a model-layer function, per `CLAUDE.md`'s "follow whichever pattern a given domain already uses."

**Files:**
- Modify: `src/models/budget.rs` (query filter only)
- Modify: `src/cli/budget.rs`
- Test: `tests/integration/mod.rs`

**Interfaces:**
- Produces: CLI `dokfin budget update <id> [--name] [--period-type] [--total] [--start-date] [--end-date] [--entity-id]`, `dokfin budget delete <id>`.
- `models::budget::list_all`'s `BudgetSummary` struct does not expose `start_date`/`end_date`/`entity_id`, so this task's tests verify the update via the fields that are visible: `name` and `total_limit`.

- [ ] **Step 1: Write the failing tests**

Append to `tests/integration/mod.rs` (after `test_budget_contribute_on_fresh_db`):

```rust
#[test]
fn test_budget_update() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args([
        "budget", "create", "--id", "b1", "--name", "Groceries", "--period-type", "monthly",
        "--total", "10000", "--start-date", "2026-01-01",
    ]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["budget", "update", "b1", "--name", "Groceries Updated", "--total", "12000"]);
    cmd.assert().success()
        .stdout(predicate::str::contains("updated"));

    let mut cmd = dokfin(&dir);
    cmd.args(["budget", "list", "--format", "json"]);
    let output = cmd.output().unwrap();
    let budgets: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(budgets.len(), 1);
    assert_eq!(budgets[0]["name"], "Groceries Updated");
    assert_eq!(budgets[0]["total_limit"], 12000.0);
}

#[test]
fn test_budget_update_not_found() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["budget", "update", "missing", "--name", "X"]);
    cmd.assert().code(2);
}

#[test]
fn test_budget_delete() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args([
        "budget", "create", "--id", "b1", "--name", "Groceries", "--period-type", "monthly",
        "--total", "10000", "--start-date", "2026-01-01",
    ]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["budget", "delete", "b1"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["budget", "list", "--format", "json"]);
    let output = cmd.output().unwrap();
    let budgets: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(budgets.len(), 0);
}

#[test]
fn test_budget_delete_not_found() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["budget", "delete", "missing"]);
    cmd.assert().code(2);
}
```

- [ ] **Step 2: Run to verify failure**

Run: `cargo test test_budget_update test_budget_delete -- --test-threads=1`
Expected: FAIL — subcommands don't exist yet.

- [ ] **Step 3: Implement**

In `src/models/budget.rs`, add `WHERE b.archived_at IS NULL` to `list_all`:

```rust
pub fn list_all(conn: &Connection) -> anyhow::Result<Vec<BudgetSummary>> {
    let mut stmt = conn.prepare(
        "SELECT b.id, b.name, b.period_type, b.total_limit, \
         COALESCE(SUM(ba.amount), 0.0) as actual_total \
         FROM budgets b \
         LEFT JOIN budget_categories bc ON bc.budget_id = b.id \
         LEFT JOIN budget_actuals ba ON ba.budget_category_id = bc.id \
         WHERE b.archived_at IS NULL \
         GROUP BY b.id, b.name, b.period_type, b.total_limit \
         ORDER BY b.start_date DESC",
    )?;
    // ... rest of function unchanged
```

In `src/cli/budget.rs`, add the import at the top:

```rust
use crate::core::errors::DokfinError;
```

Add to `BudgetSubCmd` (after `Contributions`):

```rust
    #[command(about = "Update budget fields")]
    Update(BudgetUpdateArgs),

    #[command(about = "Delete a budget")]
    Delete(BudgetDeleteArgs),
```

Add arg structs (after `BudgetContributionsArgs`):

```rust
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
```

Add arms to `run` (after the `Contributions` arm, before the closing `}` of the `match`):

```rust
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
```

- [ ] **Step 4: Run to verify pass**

Run: `cargo test test_budget_ -- --test-threads=1`
Expected: `test result: ok.`

- [ ] **Step 5: Commit**

```bash
git add src/models/budget.rs src/cli/budget.rs tests/integration/mod.rs
git commit -m "$(cat <<'EOF'
feat(budget): add update and delete commands

EOF
)"
```

---

## Task 5: `goal update` / `goal delete`

`goal create` is inline SQL in `src/cli/goal.rs`, same pattern as budget. There is no `goal get` command, so tests verify via `goal list`.

**Files:**
- Modify: `src/models/goal.rs` (query filters only)
- Modify: `src/cli/goal.rs`
- Test: `tests/integration/mod.rs`

**Interfaces:**
- Produces: CLI `dokfin goal update <id> [--name] [--entity-id] [--target-amount] [--target-date] [--current-amount]`, `dokfin goal delete <id>`.

- [ ] **Step 1: Write the failing tests**

Append to `tests/integration/mod.rs` (after `test_goal_list_and_create`):

```rust
#[test]
fn test_goal_update() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["goal", "create", "--id", "g1", "--name", "Car", "--target-amount", "500000", "--target-date", "2027-01-01"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["goal", "update", "g1", "--name", "Car Updated", "--target-amount", "600000"]);
    cmd.assert().success()
        .stdout(predicate::str::contains("updated"));

    let mut cmd = dokfin(&dir);
    cmd.args(["goal", "list", "--format", "json"]);
    let output = cmd.output().unwrap();
    let goals: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(goals.len(), 1);
    assert_eq!(goals[0]["name"], "Car Updated");
    assert_eq!(goals[0]["target_amount"], 600000.0);
}

#[test]
fn test_goal_update_not_found() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["goal", "update", "missing", "--name", "X"]);
    cmd.assert().code(2);
}

#[test]
fn test_goal_delete() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["goal", "create", "--id", "g1", "--name", "Car", "--target-amount", "500000", "--target-date", "2027-01-01"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["goal", "delete", "g1"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["goal", "list", "--format", "json"]);
    let output = cmd.output().unwrap();
    let goals: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(goals.len(), 0);
}

#[test]
fn test_goal_delete_not_found() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["goal", "delete", "missing"]);
    cmd.assert().code(2);
}
```

- [ ] **Step 2: Run to verify failure**

Run: `cargo test test_goal_update test_goal_delete -- --test-threads=1`
Expected: FAIL — subcommands don't exist yet.

- [ ] **Step 3: Implement**

In `src/models/goal.rs`, add `AND archived_at IS NULL` / `WHERE archived_at IS NULL` to both list functions:

```rust
pub fn list_by_entity(conn: &Connection, entity_id: &str) -> anyhow::Result<Vec<GoalSummary>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, target_amount, current_amount, target_date, status FROM goals \
         WHERE entity_id = ?1 AND archived_at IS NULL ORDER BY target_date",
    )?;
    // ... rest unchanged
```

```rust
pub fn list_all(conn: &Connection) -> anyhow::Result<Vec<GoalSummary>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, target_amount, current_amount, target_date, status FROM goals \
         WHERE archived_at IS NULL ORDER BY target_date",
    )?;
    // ... rest unchanged
```

In `src/cli/goal.rs`, add the import at the top:

```rust
use crate::core::errors::DokfinError;
```

Add to `GoalSubCmd` (after `Create`):

```rust
    #[command(about = "Update goal fields")]
    Update(GoalUpdateArgs),

    #[command(about = "Delete a goal")]
    Delete(GoalDeleteArgs),
```

Add arg structs (after `GoalCreateArgs`):

```rust
#[derive(Args)]
pub struct GoalUpdateArgs {
    pub id: String,

    #[arg(long)]
    pub name: Option<String>,

    #[arg(long)]
    pub entity_id: Option<String>,

    #[arg(long)]
    pub target_amount: Option<f64>,

    #[arg(long)]
    pub target_date: Option<String>,

    #[arg(long)]
    pub current_amount: Option<f64>,
}

#[derive(Args)]
pub struct GoalDeleteArgs {
    pub id: String,
}
```

Add arms to `run` (after `Create`):

```rust
        GoalSubCmd::Update(args) => {
            use rusqlite::params;
            let updated = conn.execute(
                "UPDATE goals SET \
                 name = COALESCE(?1, name), \
                 entity_id = COALESCE(?2, entity_id), \
                 target_amount = COALESCE(?3, target_amount), \
                 target_date = COALESCE(?4, target_date), \
                 current_amount = COALESCE(?5, current_amount) \
                 WHERE id = ?6 AND archived_at IS NULL",
                params![args.name, args.entity_id, args.target_amount, args.target_date, args.current_amount, args.id],
            )?;
            if updated == 0 {
                return Err(DokfinError::NotFound(format!("Goal '{}' not found", args.id)).into());
            }
            format.write_message(out, "Goal updated successfully")?;
        }
        GoalSubCmd::Delete(args) => {
            use rusqlite::params;
            let updated = conn.execute(
                "UPDATE goals SET archived_at = datetime('now') WHERE id = ?1 AND archived_at IS NULL",
                params![args.id],
            )?;
            if updated == 0 {
                return Err(DokfinError::NotFound(format!("Goal '{}' not found", args.id)).into());
            }
            format.write_message(out, "Goal deleted successfully")?;
        }
```

- [ ] **Step 4: Run to verify pass**

Run: `cargo test test_goal_ -- --test-threads=1`
Expected: `test result: ok.`

- [ ] **Step 5: Commit**

```bash
git add src/models/goal.rs src/cli/goal.rs tests/integration/mod.rs
git commit -m "$(cat <<'EOF'
feat(goal): add update and delete commands

EOF
)"
```

---

## Task 6: `chit update` / `chit delete`

`chit create`/`list` already go through `models::chit` — this task follows that pattern. Scope: `name`, `monthly_amount`, `total_members`, `total_months`, `start_date`, `entity_id`. `end_date` is excluded — nothing in the existing `chit create` path sets it either (`ChitCreateArgs` has no `end_date` field), so there is no working CLI path to give it a value in the first place; adding an update-only field for something create can't set would be inconsistent.

**Files:**
- Modify: `src/models/chit.rs`
- Modify: `src/cli/chit.rs`
- Test: `tests/integration/mod.rs`

**Interfaces:**
- Produces: `models::chit::update(conn, id: &str, name: Option<&str>, monthly_amount: Option<f64>, total_members: Option<i64>, total_months: Option<i64>, start_date: Option<&str>, entity_id: Option<&str>) -> anyhow::Result<()>`, `models::chit::delete(conn, id: &str) -> anyhow::Result<()>`. CLI: `dokfin chit update <id> [--name] [--monthly-amount] [--total-members] [--total-months] [--start-date] [--entity-id]`, `dokfin chit delete <id>`.

- [ ] **Step 1: Write the failing tests**

Append to `tests/integration/mod.rs` (after `test_chit_create_member_auction`):

```rust
#[test]
fn test_chit_update() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args([
        "chit", "create", "--id", "c1", "--name", "Vadodara Chit", "--monthly-amount", "5000",
        "--total-members", "20", "--total-months", "20", "--start-date", "2026-01-01",
    ]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["chit", "update", "c1", "--name", "Vadodara Chit Updated", "--monthly-amount", "6000"]);
    cmd.assert().success()
        .stdout(predicate::str::contains("updated"));

    let mut cmd = dokfin(&dir);
    cmd.args(["chit", "list", "--format", "json"]);
    let output = cmd.output().unwrap();
    let chits: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(chits.len(), 1);
    assert_eq!(chits[0]["name"], "Vadodara Chit Updated");
    assert_eq!(chits[0]["monthly_amount"], 6000.0);
    // untouched field survives a partial update
    assert_eq!(chits[0]["total_members"], 20);
}

#[test]
fn test_chit_update_not_found() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["chit", "update", "missing", "--name", "X"]);
    cmd.assert().code(2);
}

#[test]
fn test_chit_delete() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args([
        "chit", "create", "--id", "c1", "--name", "Vadodara Chit", "--monthly-amount", "5000",
        "--total-members", "20", "--total-months", "20", "--start-date", "2026-01-01",
    ]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["chit", "delete", "c1"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["chit", "list", "--format", "json"]);
    let output = cmd.output().unwrap();
    let chits: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(chits.len(), 0);
}

#[test]
fn test_chit_delete_not_found() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["chit", "delete", "missing"]);
    cmd.assert().code(2);
}
```

- [ ] **Step 2: Run to verify failure**

Run: `cargo test test_chit_update test_chit_delete -- --test-threads=1`
Expected: FAIL — subcommands don't exist yet.

- [ ] **Step 3: Implement**

In `src/models/chit.rs`, add the `DokfinError` import at the top:

```rust
use crate::core::errors::DokfinError;
```

Filter `list_all` and add `update`/`delete`:

```rust
pub fn list_all(conn: &Connection) -> anyhow::Result<Vec<ChitFund>> {
    let mut stmt = conn.prepare("SELECT id, entity_id, name, monthly_amount, total_members, total_months, start_date, end_date FROM chit_funds WHERE archived_at IS NULL ORDER BY start_date DESC")?;
    let rows = stmt.query_map([], |row| Ok(ChitFund {
        id: row.get(0)?, entity_id: row.get(1)?, name: row.get(2)?,
        monthly_amount: row.get(3)?, total_members: row.get(4)?,
        total_months: row.get(5)?, start_date: row.get(6)?, end_date: row.get(7)?,
    }))?;
    let mut result = Vec::new();
    for row in rows { result.push(row?); }
    Ok(result)
}

pub fn update(
    conn: &Connection,
    id: &str,
    name: Option<&str>,
    monthly_amount: Option<f64>,
    total_members: Option<i64>,
    total_months: Option<i64>,
    start_date: Option<&str>,
    entity_id: Option<&str>,
) -> anyhow::Result<()> {
    let updated = conn.execute(
        "UPDATE chit_funds SET \
         name = COALESCE(?1, name), \
         monthly_amount = COALESCE(?2, monthly_amount), \
         total_members = COALESCE(?3, total_members), \
         total_months = COALESCE(?4, total_months), \
         start_date = COALESCE(?5, start_date), \
         entity_id = COALESCE(?6, entity_id) \
         WHERE id = ?7 AND archived_at IS NULL",
        params![name, monthly_amount, total_members, total_months, start_date, entity_id, id],
    )?;
    if updated == 0 {
        return Err(DokfinError::NotFound(format!("Chit fund '{id}' not found")).into());
    }
    Ok(())
}

pub fn delete(conn: &Connection, id: &str) -> anyhow::Result<()> {
    let updated = conn.execute(
        "UPDATE chit_funds SET archived_at = datetime('now') WHERE id = ?1 AND archived_at IS NULL",
        params![id],
    )?;
    if updated == 0 {
        return Err(DokfinError::NotFound(format!("Chit fund '{id}' not found")).into());
    }
    Ok(())
}
```

In `src/cli/chit.rs`, add to `ChitSubCmd` (after `Create`):

```rust
    #[command(about = "Update chit fund fields")]
    Update(ChitUpdateArgs),
    #[command(about = "Delete a chit fund")]
    Delete(ChitDeleteArgs),
```

Add arg structs (after `ChitCreateArgs`):

```rust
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
```

Add arms to `run` (after `Create`):

```rust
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
```

- [ ] **Step 4: Run to verify pass**

Run: `cargo test test_chit_ -- --test-threads=1`
Expected: `test result: ok.`

- [ ] **Step 5: Commit**

```bash
git add src/models/chit.rs src/cli/chit.rs tests/integration/mod.rs
git commit -m "$(cat <<'EOF'
feat(chit): add update and delete commands

EOF
)"
```

---

## Task 7: `portfolio holding update` / `portfolio holding delete`

Scope matches exactly what `web/src/lib/configs/holding.js` exposes today (`name`, `type`, `entity_id`, `symbol`, `quantity`, `avg_price`, `buy_date`, `broker`) — `owner_entity_id`, `ownership_type`, and `goal_id` exist on `HoldingAddArgs` but nothing in this plan surfaces them in the UI, so they're left out of `update` too (add if a future UI need shows up).

**Files:**
- Modify: `src/models/holding.rs`
- Modify: `src/cli/portfolio.rs`
- Test: `tests/integration/mod.rs`

**Interfaces:**
- Produces: `models::holding::update(conn, id: &str, name: Option<&str>, holding_type: Option<&str>, entity_id: Option<&str>, symbol: Option<&str>, quantity: Option<f64>, avg_price: Option<f64>, buy_date: Option<&str>, broker: Option<&str>) -> anyhow::Result<()>`, `models::holding::delete(conn, id: &str) -> anyhow::Result<()>`. CLI: `dokfin portfolio holding update <id> [--name] [--type] [--entity-id] [--symbol] [--quantity] [--avg-price] [--buy-date] [--broker]`, `dokfin portfolio holding delete <id>`.

- [ ] **Step 1: Write the failing tests**

Append to `tests/integration/mod.rs` (find any existing `test_holding_*` test and append after it; if none exists, append at end of file before the final closing of the file):

```rust
#[test]
fn test_holding_update() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["portfolio", "holding", "add", "--id", "h1", "--name", "Infosys", "--type", "stock", "--quantity", "10", "--avg-price", "1500"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["portfolio", "holding", "update", "h1", "--name", "Infosys Ltd", "--quantity", "15"]);
    cmd.assert().success()
        .stdout(predicate::str::contains("updated"));

    let mut cmd = dokfin(&dir);
    cmd.args(["portfolio", "holding", "get", "h1", "--format", "json"]);
    let output = cmd.output().unwrap();
    let holding: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(holding["name"], "Infosys Ltd");
    assert_eq!(holding["quantity"], 15.0);
    // untouched field survives a partial update
    assert_eq!(holding["avg_price"], 1500.0);
}

#[test]
fn test_holding_update_not_found() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["portfolio", "holding", "update", "missing", "--name", "X"]);
    cmd.assert().code(2);
}

#[test]
fn test_holding_delete() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["portfolio", "holding", "add", "--id", "h1", "--name", "Infosys", "--type", "stock", "--quantity", "10", "--avg-price", "1500"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["portfolio", "holding", "delete", "h1"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["portfolio", "holding", "list", "--format", "json"]);
    let output = cmd.output().unwrap();
    let holdings: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(holdings.len(), 0);

    let mut cmd = dokfin(&dir);
    cmd.args(["portfolio", "holding", "get", "h1"]);
    cmd.assert().code(2);
}

#[test]
fn test_holding_delete_not_found() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["portfolio", "holding", "delete", "missing"]);
    cmd.assert().code(2);
}
```

- [ ] **Step 2: Run to verify failure**

Run: `cargo test test_holding_update test_holding_delete -- --test-threads=1`
Expected: FAIL — subcommands don't exist yet.

- [ ] **Step 3: Implement**

In `src/models/holding.rs`, filter `get`, `list_by_entity`, `list_all`, and add `update`/`delete`:

```rust
pub fn get(conn: &Connection, id: &str) -> anyhow::Result<Holding> {
    conn.query_row(
        "SELECT id, entity_id, type, symbol, name, quantity, avg_price, buy_date, broker, \
         owner_entity_id, ownership_type, joint_owners_json, goal_id, created_at \
         FROM holdings WHERE id = ?1 AND archived_at IS NULL",
        params![id],
        |row| {
            Ok(Holding {
                id: row.get(0)?,
                entity_id: row.get(1)?,
                holding_type: row.get(2)?,
                symbol: row.get(3)?,
                name: row.get(4)?,
                quantity: row.get(5)?,
                avg_price: row.get(6)?,
                buy_date: row.get(7)?,
                broker: row.get(8)?,
                owner_entity_id: row.get(9)?,
                ownership_type: row.get(10)?,
                joint_owners_json: row.get(11)?,
                goal_id: row.get(12)?,
                created_at: row.get(13)?,
            })
        },
    )
    .map_err(|_| DokfinError::NotFound(format!("Holding '{id}' not found")).into())
}
```

```rust
pub fn list_by_entity(conn: &Connection, entity_id: &str) -> anyhow::Result<Vec<Holding>> {
    let mut stmt = conn.prepare(
        "SELECT id, entity_id, type, symbol, name, quantity, avg_price, buy_date, broker, \
         owner_entity_id, ownership_type, joint_owners_json, goal_id, created_at \
         FROM holdings WHERE entity_id = ?1 AND type != 'fd' AND archived_at IS NULL ORDER BY type, name",
    )?;
    // ... rest unchanged
```

```rust
pub fn list_all(conn: &Connection) -> anyhow::Result<Vec<Holding>> {
    let mut stmt = conn.prepare(
        "SELECT id, entity_id, type, symbol, name, quantity, avg_price, buy_date, broker, \
         owner_entity_id, ownership_type, joint_owners_json, goal_id, created_at \
         FROM holdings WHERE archived_at IS NULL ORDER BY type, name",
    )?;
    // ... rest unchanged
```

Add at the end of `src/models/holding.rs`:

```rust
pub fn update(
    conn: &Connection,
    id: &str,
    name: Option<&str>,
    holding_type: Option<&str>,
    entity_id: Option<&str>,
    symbol: Option<&str>,
    quantity: Option<f64>,
    avg_price: Option<f64>,
    buy_date: Option<&str>,
    broker: Option<&str>,
) -> anyhow::Result<()> {
    let updated = conn.execute(
        "UPDATE holdings SET \
         name = COALESCE(?1, name), \
         type = COALESCE(?2, type), \
         entity_id = COALESCE(?3, entity_id), \
         symbol = COALESCE(?4, symbol), \
         quantity = COALESCE(?5, quantity), \
         avg_price = COALESCE(?6, avg_price), \
         buy_date = COALESCE(?7, buy_date), \
         broker = COALESCE(?8, broker) \
         WHERE id = ?9 AND archived_at IS NULL",
        params![name, holding_type, entity_id, symbol, quantity, avg_price, buy_date, broker, id],
    )?;

    if updated == 0 {
        return Err(DokfinError::NotFound(format!("Holding '{id}' not found")).into());
    }
    Ok(())
}

pub fn delete(conn: &Connection, id: &str) -> anyhow::Result<()> {
    let updated = conn.execute(
        "UPDATE holdings SET archived_at = datetime('now') WHERE id = ?1 AND archived_at IS NULL",
        params![id],
    )?;

    if updated == 0 {
        return Err(DokfinError::NotFound(format!("Holding '{id}' not found")).into());
    }
    Ok(())
}
```

In `src/cli/portfolio.rs`, add to `HoldingSubCmd` (after `Get`):

```rust
    #[command(about = "Update a holding")]
    Update(HoldingUpdateArgs),

    #[command(about = "Delete a holding")]
    Delete(HoldingDeleteArgs),
```

Add arg structs (after `HoldingGetArgs`):

```rust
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
```

Add arms to `run_holding` (after `Get`):

```rust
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
```

- [ ] **Step 4: Run to verify pass**

Run: `cargo test test_holding_ -- --test-threads=1`
Expected: `test result: ok.`

- [ ] **Step 5: Commit**

```bash
git add src/models/holding.rs src/cli/portfolio.rs tests/integration/mod.rs
git commit -m "$(cat <<'EOF'
feat(portfolio): add holding update and delete commands

EOF
)"
```

---

## Task 8: `ledger account update` / `ledger account delete`

`book_id` is deliberately **not** editable — moving an account to a different book after journal entries have been posted against it would retroactively change which book's trial balance/balance sheet includes those entries. `type` (asset/liability/...) IS left editable (same "fix a mistake" reasoning as every other domain in this plan — e.g. an account created as `asset` by mistake, corrected to `expense`), which does mean correcting it reclassifies that account's existing entries in reports going forward — accepted, not a new invariant.

**Files:**
- Modify: `src/models/account.rs`
- Modify: `src/cli/ledger.rs`
- Test: `tests/integration/mod.rs`

**Interfaces:**
- Produces: `models::account::update(conn, id: &str, name: Option<&str>, account_type: Option<&str>, parent_id: Option<&str>) -> anyhow::Result<()>`, `models::account::delete(conn, id: &str) -> anyhow::Result<()>`. CLI: `dokfin ledger account update <id> [--name] [--type] [--parent-id]`, `dokfin ledger account delete <id>`.

- [ ] **Step 1: Write the failing tests**

Append to `tests/integration/mod.rs` (after `test_ledger_create_book_and_account`):

```rust
#[test]
fn test_ledger_account_update() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "book", "create", "--id", "bk1", "--name", "Personal"]);
    cmd.assert().success();
    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "account", "create", "--id", "a1", "--book", "bk1", "--name", "Cash", "--type", "asset"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "account", "update", "a1", "--name", "Cash in Hand"]);
    cmd.assert().success()
        .stdout(predicate::str::contains("updated"));

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "account", "get", "a1", "--format", "json"]);
    let output = cmd.output().unwrap();
    let account: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(account["name"], "Cash in Hand");
    // untouched field survives a partial update
    assert_eq!(account["type"], "asset");
}

#[test]
fn test_ledger_account_update_not_found() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "account", "update", "missing", "--name", "X"]);
    cmd.assert().code(2);
}

#[test]
fn test_ledger_account_update_invalid_type() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "book", "create", "--id", "bk1", "--name", "Personal"]);
    cmd.assert().success();
    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "account", "create", "--id", "a1", "--book", "bk1", "--name", "Cash", "--type", "asset"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "account", "update", "a1", "--type", "not-a-real-type"]);
    cmd.assert().code(1);
}

#[test]
fn test_ledger_account_delete() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "book", "create", "--id", "bk1", "--name", "Personal"]);
    cmd.assert().success();
    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "account", "create", "--id", "a1", "--book", "bk1", "--name", "Cash", "--type", "asset"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "account", "delete", "a1"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "account", "list", "--book", "bk1", "--format", "json"]);
    let output = cmd.output().unwrap();
    let accounts: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(accounts.len(), 0);

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "account", "get", "a1"]);
    cmd.assert().code(2);
}

#[test]
fn test_ledger_account_delete_not_found() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "account", "delete", "missing"]);
    cmd.assert().code(2);
}
```

- [ ] **Step 2: Run to verify failure**

Run: `cargo test test_ledger_account_update test_ledger_account_delete -- --test-threads=1`
Expected: FAIL — subcommands don't exist yet.

- [ ] **Step 3: Implement**

In `src/models/account.rs`, filter `get` and `list_by_book`, and add `update`/`delete`:

```rust
pub fn get(conn: &Connection, id: &str) -> anyhow::Result<Account> {
    conn.query_row(
        "SELECT id, book_id, name, type, parent_id, meta_json, created_at FROM accounts \
         WHERE id = ?1 AND archived_at IS NULL",
        params![id],
        |row| {
            Ok(Account {
                id: row.get(0)?,
                book_id: row.get(1)?,
                name: row.get(2)?,
                account_type: row.get(3)?,
                parent_id: row.get(4)?,
                meta_json: row.get(5)?,
                created_at: row.get(6)?,
            })
        },
    )
    .map_err(|_| DokfinError::NotFound(format!("Account '{id}' not found")).into())
}

pub fn list_by_book(conn: &Connection, book_id: &str) -> anyhow::Result<Vec<Account>> {
    let mut stmt = conn.prepare(
        "SELECT id, book_id, name, type, parent_id, meta_json, created_at \
         FROM accounts WHERE book_id = ?1 AND archived_at IS NULL ORDER BY type, name",
    )?;
    // ... rest unchanged
```

Add at the end of `src/models/account.rs`:

```rust
pub fn update(
    conn: &Connection,
    id: &str,
    name: Option<&str>,
    account_type: Option<&str>,
    parent_id: Option<&str>,
) -> anyhow::Result<()> {
    if let Some(t) = account_type {
        let valid_types = ["asset", "liability", "income", "expense", "equity"];
        if !valid_types.contains(&t) {
            return Err(DokfinError::InvalidInput(format!(
                "Invalid account type '{t}'. Must be one of: {valid_types:?}"
            ))
            .into());
        }
    }

    let updated = conn.execute(
        "UPDATE accounts SET \
         name = COALESCE(?1, name), \
         type = COALESCE(?2, type), \
         parent_id = COALESCE(?3, parent_id) \
         WHERE id = ?4 AND archived_at IS NULL",
        params![name, account_type, parent_id, id],
    )?;

    if updated == 0 {
        return Err(DokfinError::NotFound(format!("Account '{id}' not found")).into());
    }
    Ok(())
}

pub fn delete(conn: &Connection, id: &str) -> anyhow::Result<()> {
    let updated = conn.execute(
        "UPDATE accounts SET archived_at = datetime('now') WHERE id = ?1 AND archived_at IS NULL",
        params![id],
    )?;

    if updated == 0 {
        return Err(DokfinError::NotFound(format!("Account '{id}' not found")).into());
    }
    Ok(())
}
```

In `src/cli/ledger.rs`, add to `AccountSubCmd` (after `Get`):

```rust
    #[command(about = "Update an account")]
    Update(AccountUpdateArgs),

    #[command(about = "Delete an account")]
    Delete(AccountDeleteArgs),
```

Add arg structs (after `AccountGetArgs`):

```rust
#[derive(Args)]
pub struct AccountUpdateArgs {
    pub id: String,

    #[arg(long)]
    pub name: Option<String>,

    #[arg(long)]
    pub r#type: Option<String>,

    #[arg(long)]
    pub parent_id: Option<String>,
}

#[derive(Args)]
pub struct AccountDeleteArgs {
    pub id: String,
}
```

Add arms to `run_account` (after `Get`):

```rust
        AccountSubCmd::Update(args) => {
            models::account::update(conn, &args.id, args.name.as_deref(), args.r#type.as_deref(), args.parent_id.as_deref())?;
            format.write_message(out, "Account updated successfully")?;
        }
        AccountSubCmd::Delete(args) => {
            models::account::delete(conn, &args.id)?;
            format.write_message(out, "Account deleted successfully")?;
        }
```

- [ ] **Step 4: Run to verify pass**

Run: `cargo test test_ledger_account_ -- --test-threads=1`
Expected: `test result: ok.`

- [ ] **Step 5: Commit**

```bash
git add src/models/account.rs src/cli/ledger.rs tests/integration/mod.rs
git commit -m "$(cat <<'EOF'
feat(ledger): add account update and delete commands

EOF
)"
```

---

## Task 9: `ledger book update` / `ledger book delete`

**Files:**
- Modify: `src/models/book.rs`
- Modify: `src/cli/ledger.rs`
- Test: `tests/integration/mod.rs`

**Interfaces:**
- Produces: `models::book::update(conn, id: &str, name: Option<&str>, entity_id: Option<&str>, currency: Option<&str>, fiscal_year_start: Option<&str>) -> anyhow::Result<()>`, `models::book::delete(conn, id: &str) -> anyhow::Result<()>`. CLI: `dokfin ledger book update <id> [--name] [--entity-id] [--currency] [--fiscal-year-start]`, `dokfin ledger book delete <id>`.

- [ ] **Step 1: Write the failing tests**

Append to `tests/integration/mod.rs` (after the `test_ledger_account_delete_not_found` test added in Task 8):

```rust
#[test]
fn test_ledger_book_update() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "book", "create", "--id", "bk1", "--name", "Personal"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "book", "update", "bk1", "--name", "Personal Updated", "--currency", "USD"]);
    cmd.assert().success()
        .stdout(predicate::str::contains("updated"));

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "book", "get", "bk1", "--format", "json"]);
    let output = cmd.output().unwrap();
    let book: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(book["name"], "Personal Updated");
    assert_eq!(book["currency"], "USD");
    // untouched field survives a partial update
    assert_eq!(book["fiscal_year_start"], "04-01");
}

#[test]
fn test_ledger_book_update_not_found() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "book", "update", "missing", "--name", "X"]);
    cmd.assert().code(2);
}

#[test]
fn test_ledger_book_delete() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "book", "create", "--id", "bk1", "--name", "Personal"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "book", "delete", "bk1"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "book", "list", "--format", "json"]);
    let output = cmd.output().unwrap();
    let books: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(books.len(), 0);

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "book", "get", "bk1"]);
    cmd.assert().code(2);
}

#[test]
fn test_ledger_book_delete_not_found() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "book", "delete", "missing"]);
    cmd.assert().code(2);
}
```

- [ ] **Step 2: Run to verify failure**

Run: `cargo test test_ledger_book_update test_ledger_book_delete -- --test-threads=1`
Expected: FAIL — subcommands don't exist yet.

- [ ] **Step 3: Implement**

In `src/models/book.rs`, filter `get` and `list`, and add `update`/`delete`:

```rust
pub fn get(conn: &Connection, id: &str) -> anyhow::Result<Book> {
    conn.query_row(
        "SELECT id, entity_id, name, currency, fiscal_year_start, created_at FROM books \
         WHERE id = ?1 AND archived_at IS NULL",
        params![id],
        |row| {
            Ok(Book {
                id: row.get(0)?,
                entity_id: row.get(1)?,
                name: row.get(2)?,
                currency: row.get(3)?,
                fiscal_year_start: row.get(4)?,
                created_at: row.get(5)?,
            })
        },
    )
    .map_err(|_| DokfinError::NotFound(format!("Book '{id}' not found")).into())
}

pub fn list(conn: &Connection) -> anyhow::Result<Vec<Book>> {
    let mut stmt = conn.prepare(
        "SELECT id, entity_id, name, currency, fiscal_year_start, created_at FROM books \
         WHERE archived_at IS NULL ORDER BY name",
    )?;
    // ... rest unchanged
```

Add at the end of `src/models/book.rs`:

```rust
pub fn update(
    conn: &Connection,
    id: &str,
    name: Option<&str>,
    entity_id: Option<&str>,
    currency: Option<&str>,
    fiscal_year_start: Option<&str>,
) -> anyhow::Result<()> {
    let updated = conn.execute(
        "UPDATE books SET \
         name = COALESCE(?1, name), \
         entity_id = COALESCE(?2, entity_id), \
         currency = COALESCE(?3, currency), \
         fiscal_year_start = COALESCE(?4, fiscal_year_start) \
         WHERE id = ?5 AND archived_at IS NULL",
        params![name, entity_id, currency, fiscal_year_start, id],
    )?;

    if updated == 0 {
        return Err(DokfinError::NotFound(format!("Book '{id}' not found")).into());
    }
    Ok(())
}

pub fn delete(conn: &Connection, id: &str) -> anyhow::Result<()> {
    let updated = conn.execute(
        "UPDATE books SET archived_at = datetime('now') WHERE id = ?1 AND archived_at IS NULL",
        params![id],
    )?;

    if updated == 0 {
        return Err(DokfinError::NotFound(format!("Book '{id}' not found")).into());
    }
    Ok(())
}
```

In `src/cli/ledger.rs`, add to `BookSubCmd` (after `Get`):

```rust
    #[command(about = "Update a book")]
    Update(BookUpdateArgs),

    #[command(about = "Delete a book")]
    Delete(BookDeleteArgs),
```

Add arg structs (after `BookGetArgs`):

```rust
#[derive(Args)]
pub struct BookUpdateArgs {
    pub id: String,

    #[arg(long)]
    pub name: Option<String>,

    #[arg(long)]
    pub entity_id: Option<String>,

    #[arg(long)]
    pub currency: Option<String>,

    #[arg(long)]
    pub fiscal_year_start: Option<String>,
}

#[derive(Args)]
pub struct BookDeleteArgs {
    pub id: String,
}
```

Add arms to `run_book` (after `Get`):

```rust
        BookSubCmd::Update(args) => {
            models::book::update(conn, &args.id, args.name.as_deref(), args.entity_id.as_deref(), args.currency.as_deref(), args.fiscal_year_start.as_deref())?;
            format.write_message(out, "Book updated successfully")?;
        }
        BookSubCmd::Delete(args) => {
            models::book::delete(conn, &args.id)?;
            format.write_message(out, "Book deleted successfully")?;
        }
```

- [ ] **Step 4: Run to verify pass**

Run: `cargo test test_ledger_book_ -- --test-threads=1`
Expected: `test result: ok.`

Then run the full suite once to confirm nothing else regressed after all 8 backend domains:

Run: `cargo test 2>&1 | tail -5`
Expected: `test result: ok.` — total test count has grown by 32 (4 tests × 8 domains) plus the extra `test_ledger_account_update_invalid_type` from Task 8, versus the baseline before Task 1.

- [ ] **Step 5: Commit**

```bash
git add src/models/book.rs src/cli/ledger.rs tests/integration/mod.rs
git commit -m "$(cat <<'EOF'
feat(ledger): add book update and delete commands

EOF
)"
```

---

## Task 10: `ListRow.svelte` becomes optionally clickable

**Files:**
- Modify: `web/src/lib/ListRow.svelte`

**Interfaces:**
- Consumes: nothing new.
- Produces: `ListRow` gains an optional `onclick` prop (default `null`). When set, the row renders as a native `<button>` (keyboard-operable, focusable, clickable for free — no manual ARIA/keydown handling needed) instead of a `<div>`, with identical visual styling. When unset, behavior is byte-for-byte the same as today (a static, non-interactive `<div>`) — every existing call site (`Home.svelte`, `DomainPage.svelte`'s current usage, etc.) is unaffected.

- [ ] **Step 1: Change the prop list and root element**

In `web/src/lib/ListRow.svelte`, replace the `<script>` block's props and the opening/closing wrapper tags:

```svelte
<script>
  let {
    icon,
    iconBg = 'var(--neutral-50)',
    iconColor = 'var(--neutral-500)',
    title,
    subtitle = '',
    value = '',
    valueColor = 'var(--neutral-900)',
    badge = '',
    badgeBg = 'var(--neutral-50)',
    badgeColor = 'var(--neutral-500)',
    onclick = null,
  } = $props()
</script>

<svelte:element this={onclick ? 'button' : 'div'} type={onclick ? 'button' : undefined} class="list-row" {onclick}>
  {#if icon}
    {@const Icon = icon}
    <div class="list-row-icon" style="background:{iconBg}">
      <Icon size={16} strokeWidth={2} color={iconColor} aria-hidden="true" />
    </div>
  {/if}
  <div class="list-row-text">
    <div class="list-row-title">{title}</div>
    {#if subtitle}<div class="list-row-subtitle">{subtitle}</div>{/if}
  </div>
  {#if badge}
    <span class="list-row-badge" style="background:{badgeBg};color:{badgeColor}">{badge}</span>
  {:else if value}
    <div class="list-row-value" style="color:{valueColor}">{value}</div>
  {/if}
</svelte:element>
```

- [ ] **Step 2: Add button-reset styles scoped to the clickable variant**

In the same file's `<style>` block, add after the existing `.list-row` rule:

```css
  button.list-row {
    width: 100%;
    border: 1px solid var(--neutral-200);
    text-align: left;
    background: none;
    font: inherit;
    cursor: pointer;
  }
```

- [ ] **Step 3: Manually verify no regression**

Run: `cd web && npm run dev`
Open the app in a browser, visit Home (`/`) and any page whose `ListRow`s don't pass `onclick` yet (everything, until Task 12).
Expected: every row still renders identically to before — plain, non-interactive, no visible change (they're all still `<div>`s, since no caller passes `onclick` yet).

- [ ] **Step 4: Commit**

```bash
git add web/src/lib/ListRow.svelte
git commit -m "$(cat <<'EOF'
feat(web): ListRow renders as a button when given an onclick handler

EOF
)"
```

---

## Task 11: `DomainPage.svelte` gains edit and delete

Reuses the existing always-visible create-form for editing instead of introducing a new modal/sheet — tapping a row prefills the form and switches Save/Delete behavior. Config gains two optional fields (`updateCommand`, `deleteCommand`); a domain config without them keeps today's create+list-only behavior unchanged.

**Files:**
- Modify: `web/src/lib/DomainPage.svelte`
- Modify: `web/src/locales/en.json`, `web/src/locales/gu.json`, `web/src/locales/hi.json`

**Interfaces:**
- Consumes: `ListRow`'s new `onclick` prop (Task 10). `config.updateCommand`/`config.deleteCommand` — optional `string[]`, same shape as the existing `config.createCommand` (e.g. `['entity', 'update']`).
- Produces: nothing new consumed by later tasks — Task 12 just supplies the config values this task now knows how to use.

- [ ] **Step 1: Add the new locale keys**

In `web/src/locales/en.json`, insert 3 lines directly after the `"action.add": "Add",` line:

```json
  "action.add": "Add",
  "action.save": "Save",
  "action.cancel": "Cancel",
  "action.delete": "Delete",
  "confirm.delete_record": "Delete this? This can't be undone from here.",
```

In `web/src/locales/gu.json`, insert directly after `"action.add": "ઉમેરો",`:

```json
  "action.add": "ઉમેરો",
  "action.save": "સાચવો",
  "action.cancel": "રદ કરો",
  "action.delete": "ડિલીટ કરો",
  "confirm.delete_record": "આ ડિલીટ કરવું છે? આ પછી પાછું નહીં થાય.",
```

In `web/src/locales/hi.json`, insert directly after `"action.add": "जोड़ें",`:

```json
  "action.add": "जोड़ें",
  "action.save": "सहेजें",
  "action.cancel": "रद्द करें",
  "action.delete": "हटाएं",
  "confirm.delete_record": "इसे हटाएं? यह बाद में वापस नहीं होगा।",
```

- [ ] **Step 2: Rewrite `DomainPage.svelte`'s script block**

Replace the full `<script>` block in `web/src/lib/DomainPage.svelte` with:

```svelte
<script>
  import { t } from './i18n'
  import { exec } from './api'
  import PageHeader from './PageHeader.svelte'
  import EntitySelect from './EntitySelect.svelte'
  import BookSelect from './BookSelect.svelte'
  import ChipPicker from './ChipPicker.svelte'
  import ListRow from './ListRow.svelte'
  import { isMuted, primaryColumn } from './tableHeuristics.js'

  let { config } = $props()

  // ponytail: EntitySelect/BookSelect bind:value against a $bindable('') prop —
  // Svelte 5 rejects binding undefined into a bindable with a fallback, so every
  // field needs a defined starting value up front, not just the entity/book ones.
  function blankForm() {
    return Object.fromEntries((config.fields ?? []).map((f) => [f.name, '']))
  }

  let rows = $state([])
  let error = $state('')
  let loading = $state(false)
  let form = $state(blankForm())
  let filterValue = $state('')
  let columns = $state([])
  let editingId = $state(null)

  let primaryCol = $derived(primaryColumn(columns))

  function flagFor(f) {
    return `--${f.arg ?? f.name.replace(/_/g, '-')}`
  }

  function cell(value) {
    if (value === null || value === undefined) return '—'
    const s = String(value)
    return s.length > 80 ? s.slice(0, 80) + '…' : s
  }

  function rowSubtitle(row) {
    const sub = columns.find((c) => c !== primaryCol && isMuted(c))
    return sub ? cell(row[sub]) : ''
  }

  function rowValue(row) {
    const numCol = columns.find((c) => c !== primaryCol && typeof row[c] === 'number')
    return numCol !== undefined ? cell(row[numCol]) : ''
  }

  async function refresh() {
    if (!config.listCommand) {
      rows = []
      columns = []
      return
    }
    if (config.listFilter && !filterValue) {
      rows = []
      columns = []
      return
    }
    loading = true
    error = ''
    try {
      const args = [...config.listCommand]
      if (config.listFilter) args.push(flagFor(config.listFilter), filterValue)
      rows = await exec(args)
      columns = rows.length ? Object.keys(rows[0]) : []
    } catch (e) {
      error = e.message
    } finally {
      loading = false
    }
  }

  function startEdit(row) {
    editingId = row.id
    form = Object.fromEntries((config.fields ?? []).map((f) => [f.name, row[f.name] ?? '']))
  }

  function cancelEdit() {
    editingId = null
    form = blankForm()
  }

  async function submit(event) {
    event.preventDefault()
    error = ''
    const editing = editingId !== null
    const args = editing ? [...config.updateCommand, String(editingId)] : [...config.createCommand]
    for (const f of config.fields) {
      if (editing && f.name === 'id') continue
      const v = form[f.name]
      if (v === undefined || v === '' || v === null) {
        if (f.required) {
          error = $t('error.required')
          return
        }
        continue
      }
      if (f.name === 'members') {
        for (const part of String(v).split(',').map((s) => s.trim()).filter(Boolean)) {
          args.push('--member', part)
        }
        continue
      }
      args.push(flagFor(f), String(v))
    }
    try {
      await exec(args)
      cancelEdit()
      await refresh()
    } catch (e) {
      error = e.message
    }
  }

  async function remove() {
    if (editingId === null || !config.deleteCommand) return
    if (!confirm($t('confirm.delete_record'))) return
    error = ''
    try {
      await exec([...config.deleteCommand, String(editingId)])
      cancelEdit()
      await refresh()
    } catch (e) {
      error = e.message
    }
  }

  $effect(() => {
    void config
    void filterValue
    refresh()
  })
</script>
```

- [ ] **Step 3: Rewrite `DomainPage.svelte`'s markup**

Replace the markup section (everything from `<section>` to the closing `</section>`) with:

```svelte
<section>
  <PageHeader icon={config.icon} titleKey={config.titleKey} />

  {#if config.fields?.length}
    <form onsubmit={submit}>
      <div class="field-row">
        {#each config.fields as f (f.name)}
          {#if f.type === 'entity'}
            <div class="field-block">
              <EntitySelect bind:value={form[f.name]} label={$t(f.labelKey)} />
            </div>
          {:else if f.type === 'book'}
            <div class="field-block">
              <BookSelect bind:value={form[f.name]} label={$t(f.labelKey)} />
            </div>
          {:else if f.type === 'select'}
            <div class="field-block">
              <div class="field-label">{$t(f.labelKey)}</div>
              <ChipPicker
                bind:value={form[f.name]}
                options={f.options.map((opt) => ({ id: opt, label: opt }))}
              />
            </div>
          {:else}
            <label>
              {$t(f.labelKey)}
              <input
                type={f.type ?? 'text'}
                bind:value={form[f.name]}
                required={f.required}
                placeholder={f.placeholder}
                disabled={editingId !== null && f.name === 'id'}
              />
            </label>
          {/if}
        {/each}
      </div>
      <div class="field-row">
        <button type="submit">{editingId !== null ? $t('action.save') : $t('action.add')}</button>
        {#if editingId !== null}
          <button type="button" onclick={cancelEdit}>{$t('action.cancel')}</button>
          {#if config.deleteCommand}
            <button type="button" onclick={remove}>{$t('action.delete')}</button>
          {/if}
        {/if}
      </div>
    </form>
  {/if}

  {#if config.listFilter}
    <div class="field-block">
      <BookSelect bind:value={filterValue} label={$t(config.listFilter.labelKey)} />
    </div>
  {/if}

  {#if error}<p class="error">{error}</p>{/if}
  {#if loading}<p>{$t('common.loading')}</p>{/if}

  {#if rows.length}
    {#each rows as row, i (row.id ?? i)}
      <ListRow
        icon={config.icon}
        title={cell(row[primaryCol])}
        subtitle={rowSubtitle(row)}
        value={rowValue(row)}
        onclick={config.updateCommand ? () => startEdit(row) : null}
      />
    {/each}
  {:else if !loading}
    <p class="muted">{$t('common.empty')}</p>
  {/if}
</section>
```

- [ ] **Step 4: Manually verify no regression on a domain without `updateCommand`/`deleteCommand` yet**

Run: `cd web && npm run dev`
Open any `DomainPage`-driven page (none have `updateCommand` wired yet — that's Task 12), e.g. Family or Holdings.
Expected: create form and list behave exactly as before; rows are still plain (no click affordance) since `config.updateCommand` is `undefined` for every domain until Task 12.

- [ ] **Step 5: Commit**

```bash
git add web/src/lib/DomainPage.svelte web/src/locales/en.json web/src/locales/gu.json web/src/locales/hi.json
git commit -m "$(cat <<'EOF'
feat(web): DomainPage supports editing and deleting rows in-place

EOF
)"
```

---

## Task 12: Wire the 8 domain configs to the new backend commands

**Files:**
- Modify: `web/src/lib/configs/entity.js`, `family.js`, `budget.js`, `goal.js`, `chit.js`, `holding.js`, `ledger-account.js`, `ledger-book.js`

**Interfaces:**
- Consumes: `DomainPage`'s `config.updateCommand`/`config.deleteCommand` handling (Task 11); the 8 backend `update`/`delete` CLI commands (Tasks 2–9).

- [ ] **Step 1: Add `updateCommand`/`deleteCommand` to each config**

In `web/src/lib/configs/entity.js`, add two lines after `createCommand`:

```js
  createCommand: ['entity', 'create'],
  updateCommand: ['entity', 'update'],
  deleteCommand: ['entity', 'delete'],
```

In `web/src/lib/configs/family.js`:

```js
  createCommand: ['family', 'create'],
  updateCommand: ['family', 'update'],
  deleteCommand: ['family', 'delete'],
```

In `web/src/lib/configs/budget.js`:

```js
  createCommand: ['budget', 'create'],
  updateCommand: ['budget', 'update'],
  deleteCommand: ['budget', 'delete'],
```

In `web/src/lib/configs/goal.js`:

```js
  createCommand: ['goal', 'create'],
  updateCommand: ['goal', 'update'],
  deleteCommand: ['goal', 'delete'],
```

In `web/src/lib/configs/chit.js`:

```js
  createCommand: ['chit', 'create'],
  updateCommand: ['chit', 'update'],
  deleteCommand: ['chit', 'delete'],
```

In `web/src/lib/configs/holding.js`:

```js
  createCommand: ['portfolio', 'holding', 'add'],
  updateCommand: ['portfolio', 'holding', 'update'],
  deleteCommand: ['portfolio', 'holding', 'delete'],
```

In `web/src/lib/configs/ledger-account.js`:

```js
  createCommand: ['ledger', 'account', 'create'],
  updateCommand: ['ledger', 'account', 'update'],
  deleteCommand: ['ledger', 'account', 'delete'],
```

In `web/src/lib/configs/ledger-book.js`:

```js
  createCommand: ['ledger', 'book', 'create'],
  updateCommand: ['ledger', 'book', 'update'],
  deleteCommand: ['ledger', 'book', 'delete'],
```

- [ ] **Step 2: Build check**

Run: `cd web && npm run build`
Expected: builds cleanly, no errors.

- [ ] **Step 3: Manually verify the full edit/delete flow in a browser**

Run: `cd web && npm run dev` (and in another terminal, run the `dokfin serve` backend the dev server proxies to, or whatever the existing dev workflow is — check `web/README` or `package.json`/`vite.config.js` proxy settings if unsure which port/command).

For **at least Entity and one other domain** (e.g. Holdings), in the browser:
1. Create a record via the existing form.
2. Confirm it now appears as a clickable row (cursor changes to pointer on hover).
3. Click the row — confirm the form above populates with that row's values, the `id` field is greyed out/disabled, the submit button now reads "Save", and "Cancel" and "Delete" buttons appear.
4. Change a field and click "Save" — confirm the list refreshes and shows the updated value, and the form resets to create mode.
5. Click a row again, then click "Delete" — confirm a browser confirm dialog appears; cancelling it leaves the record; confirming it removes the record from the list.
6. Click "Cancel" mid-edit (without saving) — confirm the form resets to create mode without changing the record.

Expected: all six behaviors work as described, in both domains tested.

- [ ] **Step 4: Commit**

```bash
git add web/src/lib/configs/entity.js web/src/lib/configs/family.js web/src/lib/configs/budget.js web/src/lib/configs/goal.js web/src/lib/configs/chit.js web/src/lib/configs/holding.js web/src/lib/configs/ledger-account.js web/src/lib/configs/ledger-book.js
git commit -m "$(cat <<'EOF'
feat(web): wire edit/delete into entity, family, budget, goal, chit,
holding, ledger account and ledger book pages

EOF
)"
```

---

## Self-Review

**Spec coverage:**
- Data model change (`archived_at`, migration mechanics) → Task 1. ✓
- 8× backend `update`/`delete` → Tasks 2–9. ✓
- `DomainPage` reuses inline form, no new modal → Task 11. ✓
- `ListRow` gets `onclick` → Task 10. ✓
- Config wiring per domain → Task 12. ✓
- Testing (integration tests per domain, safety of deleting referenced books/accounts) → covered in Tasks 2–9's test steps; `test_ledger_account_delete`/`test_ledger_book_*` specifically exercise a book/account created via the same flow used elsewhere, and existing `test_ledger_create_book_and_account`-style tests elsewhere in the suite already prove entries still work against books/accounts untouched by this plan — no test here re-verifies "a deleted book's old entries still list fine" as its own case since the delete implementation never touches `entries`/`entry_lines` at all (soft-delete only ever writes to the 8 target tables), so there is nothing in the entries path that could break.
- Out-of-scope items (ledger entries, insurance/loan/realestate, event-history tables, restore, show-archived toggle) → none of the 12 tasks touch any of them. ✓

**Placeholder scan:** no TBD/TODO; every step has complete, runnable code; no "similar to Task N" references — each domain's full code is repeated in its own task.

**Type consistency:** checked every `models::*::update`/`delete` signature against its corresponding `cli/*.rs` call site — parameter order and `Option<&str>`/`Option<f64>`/`Option<i64>` types match `args.field.as_deref()`/`args.field` usage in each task. `DokfinError` import added explicitly wherever a file didn't already have it (`cli/budget.rs`, `cli/goal.rs`, `models/chit.rs`).

## Execution Handoff

Plan complete and saved to `docs/superpowers/plans/2026-07-09-crud-phase1-master-data.md`. Two execution options:

1. **Subagent-Driven (recommended)** - I dispatch a fresh subagent per task, review between tasks, fast iteration
2. **Inline Execution** - Execute tasks in this session using executing-plans, batch execution with checkpoints

Which approach?
