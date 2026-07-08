# Family Launch Readiness Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [x]`) syntax for tracking.

**Goal:** Make `dokfin` usable by a non-technical family today: fix the one confirmed crash-on-first-run bug, give the family a one-page "how do I start this" doc, and smoke-test the built web app end-to-end so no other page-load crash ships.

**Architecture:** No new subsystems. Task 1 is a bugfix inside the existing `config seed-demo` path (`src/cli/config.rs` + `demo/seed.sql`) plus a regression test. Task 2 is a single new doc at the repo root. Task 3 is a manual/scripted verification pass over the already-built Svelte SPA (`web/dist`, served by `dokfin serve`), fixing whatever it finds.

**Tech Stack:** Rust (rusqlite, clap), Svelte 5 + Vite (already built), `npx playwright` for browser verification (already used in this repo, per `.playwright-cli/` output dumps).

## Global Constraints

- Never write against `~/.dokfin/dokfin.db` — use `tempdir()` + `-D <path>` per existing test helpers in `tests/integration/mod.rs`.
- `migrations/001_initial.sql` is the single schema source of truth (per `CLAUDE.md`). Nothing else should define `CREATE TABLE` statements for tables it already covers.
- Every CLI output still goes through `OutputFormat::write*`, never hand-rolled `println!`.
- Don't add scope beyond what's below (no auth, no Docker, no CI) — not asked for.

---

### Task 1: Fix `config seed-demo` schema drift

**Problem (confirmed by diffing column lists programmatically):** `demo/seed.sql` carries its own copy of the schema for 8 tables, independently written before `migrations/001_initial.sql` grew `CREATE TABLE` statements for the same tables in a later commit. The two now disagree. `config seed-demo` never calls `db::initialize`, so it runs *only* against `demo/seed.sql`'s own (stale) copy. Two concrete failures today:
1. `budget_contributions`: seed's columns are `(contributor_entity_id, amount, date, narration)`; the migration/CLI (`src/cli/budget.rs`) use `(contributor, amount, created_at)`. After `config seed-demo`, `dokfin budget contributions <id>` throws `no such column: contributor`.
2. Four tables the migration has — `nav_history`, `net_worth_snapshots`, `retirement_plans`, `sip_configs` — don't exist at all after `config seed-demo`, so any SIP/retirement/net-worth command throws `no such table`.

Also drifted but with **no seed data to break** (verified by reading each block): `chit_auctions`, `cross_book_refs`, `expense_splits`, `expense_split_lines`, `asset_pledges` all have a `CREATE TABLE` in `demo/seed.sql` with zero `INSERT`s. `chit_members`'s `INSERT` already names its columns explicitly and every name it uses exists in the migration, so it's fine as-is.

**Fix:** Make `config seed-demo` run the real migration first, then strip `demo/seed.sql` down to pure data. Once `db::initialize` runs first, *every* plain (non-`IF NOT EXISTS`) `CREATE TABLE`/`CREATE INDEX` seed.sql still carries collides with the migration's own version ("table X already exists") — so all 31 `CREATE TABLE` and 18 `CREATE INDEX` statements in seed.sql come out, not just the 8 originally-drifted ones. Column lists for the other 31 tables were verified to already match the migration (structural diff, false positives from inline `--` comments excluded), so this is safe. Only the two `INSERT`s that actually carried now-incompatible data (`budget_contributions`, `chit_funds`) needed rewriting.

**Files:**
- Modify: `src/cli/config.rs:60-83` (the `ConfigSubCmd::SeedDemo` arm)
- Modify: `demo/seed.sql` (delete 8 `CREATE TABLE` blocks; rewrite 2 `INSERT`s)
- Test: `tests/integration/mod.rs` (new test near existing `test_config_seed_demo_networth` at line 1395)

**Interfaces:**
- Consumes: `crate::core::db::initialize(&rusqlite::Connection) -> anyhow::Result<()>` (existing, already imported in `config.rs` via `use crate::core::db;`)
- Produces: nothing new consumed by later tasks.

- [x] **Step 1: Write the failing test**

Add to `tests/integration/mod.rs`, right after `test_config_seed_demo_networth` (ends at line 1413):

```rust
#[test]
fn test_config_seed_demo_budget_contributions_and_chit() {
    let dir = tempdir().unwrap();
    let db_path = test_db_path(&dir);

    let mut cmd = Command::cargo_bin("dokfin").unwrap();
    cmd.arg("-D").arg(db_path.to_str().unwrap());
    cmd.args(["config", "seed-demo", "--force"]);
    cmd.assert().success();

    // budget_contributions: seed data must be readable through the real (migration) schema
    let mut cmd = dokfin(&dir);
    cmd.args(["budget", "contributions", "budget-priya-wedding", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    let contributions: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let rows = contributions.as_array().unwrap();
    assert_eq!(rows.len(), 4);
    assert_eq!(rows[0]["contributor"], "entity-bhupendra");
    assert_eq!(rows[0]["amount"], 1000000.0);

    // chit_funds: seed data must satisfy the migration's NOT NULL total_members column
    let mut cmd = dokfin(&dir);
    cmd.args(["chit", "list", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    let funds: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(funds[0]["id"], "chit-vadodara-1");
    assert_eq!(funds[0]["total_members"], 4);

    // tables the migration adds that seed.sql never created must exist and be queryable
    for args in [
        vec!["sip", "list"],
        vec!["retirement", "plan", "list"],
        vec!["snapshot", "list"],
    ] {
        let mut cmd = dokfin(&dir);
        cmd.args(&args).arg("--format").arg("json");
        let output = cmd.output().unwrap();
        assert!(
            output.status.success(),
            "{:?} failed: {}", args, String::from_utf8_lossy(&output.stderr)
        );
    }
}
```

(Check `retirement plan list` and `snapshot list` are the right subcommand spelling by running `cargo run -- retirement plan --help` and `cargo run -- snapshot --help` if unsure — adjust the args before running.)

- [x] **Step 2: Run test to verify it fails**

Run: `cargo test test_config_seed_demo_budget_contributions_and_chit -- --nocapture`
Expected: FAIL — first failure will be the `budget contributions` assertion, `stderr` containing `no such column: contributor`.

- [x] **Step 3: Make `config seed-demo` run the real schema first**

In `src/cli/config.rs`, inside the `ConfigSubCmd::SeedDemo(args) => { ... }` arm, change:

```rust
            let conn = rusqlite::Connection::open(&db_path)?;
            conn.execute_batch(include_str!("../../demo/seed.sql"))?;
```

to:

```rust
            let conn = rusqlite::Connection::open(&db_path)?;
            db::initialize(&conn)?;
            conn.execute_batch(include_str!("../../demo/seed.sql"))?;
```

- [x] **Step 4: Strip every `CREATE TABLE`/`CREATE INDEX` statement from `demo/seed.sql`**

Once `db::initialize` runs first, seed.sql only needs to be data. Remove all 31 `CREATE TABLE ... );` blocks and all 18 `CREATE INDEX ...;` lines, leaving comments and `INSERT INTO ...` statements untouched. A small script does this safely (matches `CREATE TABLE` to its closing `);` on its own line, `CREATE INDEX` to its closing `;`):

```python
lines = open('demo/seed.sql').read().split('\n')
out, i = [], 0
while i < len(lines):
    s = lines[i].strip()
    if s.startswith('CREATE TABLE'):
        while lines[i].strip() != ');': i += 1
        i += 1
        continue
    if s.startswith('CREATE INDEX'):
        while not lines[i].rstrip().endswith(';'): i += 1
        i += 1
        continue
    out.append(lines[i]); i += 1
open('demo/seed.sql', 'w').write('\n'.join(out))
```

Verify after running: `grep -c "^CREATE" demo/seed.sql` → `0`, and `grep -c "^INSERT INTO" demo/seed.sql` → `51` (unchanged from before). Then sanity-check the result executes cleanly against a freshly-migrated DB directly with `sqlite3` before touching the CLI:

```bash
rm -f /tmp/seed-check.db
sqlite3 /tmp/seed-check.db < migrations/001_initial.sql
sqlite3 /tmp/seed-check.db < demo/seed.sql   # must print no errors
```

- [x] **Step 5: Rewrite the `budget_contributions` block**

Find (around line 769-783):

```sql
-- Budget contributors (who paid for what)
CREATE TABLE budget_contributions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    budget_id TEXT NOT NULL REFERENCES budgets(id),
    contributor_entity_id TEXT REFERENCES entities(id),
    amount REAL NOT NULL,
    date TEXT,
    narration TEXT,
    created_at TEXT DEFAULT (datetime('now'))
);
INSERT INTO budget_contributions (id, budget_id, contributor_entity_id, amount, date, narration) VALUES
(1,'budget-priya-wedding', 'entity-bhupendra', 1000000, '2023-02-01', 'Main wedding expenses'),
(2,'budget-priya-wedding', 'entity-vipul',      350000, '2023-02-10', 'Jewellery contribution'),
(3,'budget-priya-wedding', 'entity-jay',        200000, '2023-03-01', 'Mandap decoration + catering'),
(4,'budget-priya-wedding', 'entity-vipul',        50000, '2023-03-15', 'Photographer additional');
```

Replace with (drop the `CREATE TABLE`; map `contributor_entity_id` → the migration's `contributor` column; use `created_at` in place of the dropped `date` column so seeded rows keep their original chronology; drop `narration`, which the migration schema has no column for):

```sql
-- Budget contributors (who paid for what)
INSERT INTO budget_contributions (id, budget_id, contributor, amount, created_at) VALUES
(1,'budget-priya-wedding', 'entity-bhupendra', 1000000, '2023-02-01'),
(2,'budget-priya-wedding', 'entity-vipul',      350000, '2023-02-10'),
(3,'budget-priya-wedding', 'entity-jay',        200000, '2023-03-01'),
(4,'budget-priya-wedding', 'entity-vipul',        50000, '2023-03-15');
```

- [x] **Step 6: Rewrite the `chit_funds` block**

Find (around line 830-846):

```sql
CREATE TABLE chit_funds (
    id TEXT PRIMARY KEY,
    entity_id TEXT REFERENCES entities(id),
    name TEXT NOT NULL,
    total_months INTEGER NOT NULL,
    monthly_amount REAL NOT NULL,
    start_date TEXT NOT NULL,
    current_month INTEGER DEFAULT 1,
    status TEXT DEFAULT 'active' CHECK(status IN ('active','completed','defaulted')),
    created_at TEXT DEFAULT (datetime('now'))
);
-- Bhupendra participates in a chit. Let's say it's Month 14 of 30.
INSERT INTO chit_funds VALUES
('chit-vadodara-1', 'entity-bhupendra', 'Vadodara Vyapari Chit Fund Group A', 30, 10000, '2024-04-01', 14, 'active', '2024-04-01');
```

Replace with (drop `CREATE TABLE`; migration's column order is `id, entity_id, name, monthly_amount, total_members, total_months, start_date, end_date, created_at`; `total_members` is `NOT NULL` in the migration and has no equivalent in the old seed row — the 4 rows already seeded into `chit_members` right below fix the count; `current_month`/`status` have no migration column and are dropped; `end_date` is nullable, left out):

```sql
-- Bhupendra participates in a chit. Let's say it's Month 14 of 30.
INSERT INTO chit_funds (id, entity_id, name, monthly_amount, total_members, total_months, start_date, created_at) VALUES
('chit-vadodara-1', 'entity-bhupendra', 'Vadodara Vyapari Chit Fund Group A', 10000, 4, 30, '2024-04-01', '2024-04-01');
```

- [x] **Step 7: Run test to verify it passes**

Run: `cargo test test_config_seed_demo_budget_contributions_and_chit -- --nocapture`
Expected: PASS

- [x] **Step 8: Run the full suite to confirm no regressions**

Run: `cargo test`
Expected: all tests pass (65 total: 64 existing + 1 new).

- [x] **Step 9: Commit**

```bash
git add src/cli/config.rs demo/seed.sql tests/integration/mod.rs
git commit -m "fix(seed-demo): run real schema before seeding, fix drifted demo data

config seed-demo never called db::initialize, so it ran only against
demo/seed.sql's own copy of the schema for 8 tables — a copy that
predates and disagrees with migrations/001_initial.sql. Symptoms:
'no such column: contributor' on budget contributions, and 'no such
table' for sip/retirement/net-worth commands (4 tables seed.sql never
created at all).

Fix: call db::initialize first, then strip the duplicated CREATE
TABLE statements out of seed.sql and fix the two INSERTs whose data
no longer matched the real schema."
```

---

### Task 2: Add a family quickstart doc

**Files:**
- Create: `QUICKSTART.md` (repo root)

**Interfaces:** None — pure documentation, no code.

- [x] **Step 1: Write `QUICKSTART.md`**

```markdown
# Running DokFin

One-time setup:

```bash
make web-build   # builds the web app (needs `bun`)
cargo build --release
```

Every time you want to use it:

```bash
make serve
```

Then open **http://localhost:5000** in a browser. Leave the terminal window open — closing it stops the app.

## First time in the app

- Click **Setup** in the sidebar and fill in your name and family name. This creates your ledger book and starting accounts.
- Or, to explore with sample data first: `cargo run -- config seed-demo --force`, then `make serve`. This loads a fictional family (the "Shah Parivaar") so you can see every screen populated before switching to your own data.

## Where your data lives

Everything is stored locally in `~/.dokfin/dokfin.db` — nothing leaves your computer. Back it up like any other file (or use the **Backup** page in the app).

## Something broke?

Run `cargo test` from the project folder — if that passes, the problem is likely data-specific, not a bug in the app itself.
```

- [x] **Step 2: Commit**

```bash
git add QUICKSTART.md
git commit -m "docs: add family-facing quickstart guide"
```

---

### Task 3: Browser smoke test of the built web app

**Goal:** Catch any page that throws on load or on first interaction, before the family does. This is exploratory — findings are unknown up front, so each fix gets its own commit as it's found, following this procedure rather than a pre-written test list.

**Files:** Unknown until run — whichever page-level `.svelte`/config file the walkthrough flags.

- [x] **Step 1: Build and launch**

```bash
make web-build
cargo build
cargo run -- config seed-demo --force
cargo run -- serve --static-dir web/dist
```

Leave this running. In a second terminal, confirm it's up: `curl -s localhost:5000 | head -5` should return HTML.

- [x] **Step 2: Drive it with a real browser and capture console errors**

Use the `run` skill (it already knows how to launch and screenshot this kind of app) or `npx playwright` directly, to visit every route below and capture any JS console error or blank-page render. Full route list, from `web/src/App.svelte`:

```
/  /setup  /entity  /family  /goal  /budget  /budget-contribute  /holding  /sip
/ledger-book  /ledger-account  /journal-entry  /loan  /insurance  /realestate
/chit  /chit-detail  /expense  /expense-detail  /expense-settlement  /invoice
/retirement  /snapshot  /backup  /tax-capital-gains  /tax-itr  /tax-80c
/tax-80d  /tax-tds  /retirement-corpus  /retirement-withdraw  /retirement-score
/loan-schedule  /loan-whatif  /sync-epfo  /sync-zerodha
```

Since routing is hash-based (`web/src/lib/router.js`), each is reachable at `http://localhost:5000/#<path>`, e.g. `http://localhost:5000/#/chit`.

For any page backed by a `DetailPage` config (`/chit-detail`, `/expense-detail`) or that needs an existing ID, use one seeded by `config seed-demo` (e.g. `chit-vadodara-1`, `budget-priya-wedding`) so the page has real data to render rather than a permanent empty state.

- [x] **Step 2: For each broken page found, fix and commit separately**

For each console error or blank render:
1. Reproduce the underlying failure directly against the CLI (`cargo run -- <same args the page's config sends>`) to confirm whether it's a backend bug (missing table/column, same class as Task 1) or a frontend bug (config file referencing a field the API doesn't return).
2. Fix at the source — backend bugs go in the relevant `src/cli/*.rs` or `src/models/*.rs`; frontend bugs go in the relevant `web/src/lib/configs/*.js` or `.svelte` file.
3. Re-visit the page to confirm the fix.
4. Commit with a message naming the specific page and symptom, e.g.:

```bash
git commit -m "fix(web): <page> — <what was broken>"
```

- [x] **Step 3: Final full-suite check**

Run: `cargo test`
Expected: all tests still pass.

Run: `make web-build` again if any frontend file changed, to confirm the production build still compiles clean.

- [x] **Step 4: Stop the running server**

Kill the `cargo run -- serve` process from Step 1.

---

## Self-Review

- **Spec coverage:** Task 1 covers the confirmed schema-drift bug (reported end of prior session). Task 2 covers "family can start using it effortlessly" — there was no README/quickstart at all before this plan. Task 3 covers CLAUDE.md's requirement to verify UI changes in a real browser before claiming done, and is the only way to catch bugs in the other 30+ pages this plan doesn't otherwise touch.
- **Placeholder scan:** Task 1 and 2 have complete code for every step. Task 3's fix steps are necessarily generic (bugs aren't known yet) but the *procedure* to find and fix them is concrete and executable, not a vague "test thoroughly."
- **Type/name consistency:** Verified `db::initialize` signature against its existing call site in `src/cli/main` flow; verified `budget contributions <id>` and `chit list` CLI arg shapes against `src/cli/budget.rs` and `src/cli/chit.rs` directly before writing the test.
