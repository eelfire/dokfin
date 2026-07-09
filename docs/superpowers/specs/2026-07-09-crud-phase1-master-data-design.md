# CRUD Phase 1 — Master Data Design

## Goal

Today the web app (and CLI) can Create and List records, but never Update or Delete them — not in the UI, and mostly not in the Rust backend either. This is the first of a multi-phase rollout to make records fixable and removable, starting with the 8 "master data" domains people actually fat-finger: `entity`, `family`, `budget`, `goal`, `chit` (fund definition), `holding`, `ledger account`, `ledger book`.

## Problem

`DomainPage.svelte`, the generic component driving ~20 of the web app's ~30 pages, only renders a create-form + a list. There is no way to fix a typo in an entity's name or a budget's total, and no way to remove a record created by mistake — via the UI or the CLI. Checked `src/cli/*.rs` and `src/models/*.rs` directly: outside a handful of narrow `status` toggles (`entity status`, `family status`) and unrelated `delete` commands on different domains (`backup`, `retirement plan`, `sip`, `snapshot`), full field `update` and record `delete` simply don't exist for these 8 domains.

## Scope

**In scope (Phase 1):** `entity`, `family`, `budget`, `goal`, `chit` (the `chit_funds` definition only, not members/auctions), `holding`, `ledger account`, `ledger book`. All 8 already support `create` + `list` + `get` today.

**Explicitly out of scope, deferred to later phases:**
- `insurance policy`, `loan`, `realestate property` — these don't have `create` yet either; a bigger lift, separate phase.
- Event/history records: `chit_members`, `chit_auctions`, `expense_splits`, `budget_contributions`, `sip nav_history` — these represent things that happened, not reference data; "editing" them is a different design problem (more like void/reverse) than fixing a master-data typo.
- `ledger entry` (journal entries) — **stays immutable by design**. CLAUDE.md states entries are append-only; corrections happen via reversal entries, which already exist as a first-class concept in the schema (`entries.is_reversal`, `reverses_entry_id`). No CRUD work touches this table. A "Reverse" UI action is a candidate for a future phase, not this one.
- A "show archived" toggle / `restore` command — skipped; add if someone actually needs to undo a delete.

## Backend design

### Delete = soft delete via a new `archived_at` column

None of the 8 target tables has a column that means "the user deleted this." Three (`entities`, `family_members`, `goals`) have a `status` enum, but it encodes real-world state (`deceased`, `achieved`, `dormant`) — repurposing it for "removed by mistake" would misrepresent that state elsewhere in the app (e.g. a report reading `status = 'dormant'` shouldn't mean "someone hit delete"). The other five (`budgets`, `books`, `accounts`, `chit_funds`, `holdings`) have no status column at all.

Rather than 8 special cases, add one uniform nullable `archived_at TEXT` column to all 8 tables. `delete <id>` sets it to `datetime('now')`. `list` gains `WHERE archived_at IS NULL`. Because nothing is physically removed, this is always safe regardless of what references the row — deleting a `ledger book` that already has journal entries just hides it from active lists/pickers; the entries themselves (immutable per above) are untouched.

**Migration mechanics — the part that needs care:** `core::db::initialize()` currently just does `execute_batch(SCHEMA)` on every startup, where `SCHEMA` is `001_initial.sql` full of `CREATE TABLE IF NOT EXISTS`. That's idempotent for *new* tables but does nothing for a column added to a table that already exists in a live `~/.dokfin/dokfin.db` — which is the actual database in use. So:
1. Add `archived_at TEXT` to the 8 `CREATE TABLE` statements in `001_initial.sql` (covers fresh installs).
2. Add explicit `ALTER TABLE <table> ADD COLUMN archived_at TEXT` statements in `core::db::initialize()`, run after the batch, one per table, each tolerating a "duplicate column name" error so re-running on an already-migrated DB is a no-op (covers existing installs). There's no prior precedent for altering an existing table in this codebase — new tables have always just been appended to the schema file — so this establishes the idiom for the next time a column needs to be added to an existing table.

### `update` and `delete` CLI commands, one pair per domain

- `dokfin <domain> update <id> [--field value ...]` — every flag optional, mirrors the corresponding `create` args as `Option<T>`. Only supplied fields are written, via `UPDATE ... SET col = COALESCE(?, col), ...`, following the style already used by `models::entity::update_status`. `id` is never editable. 0 rows affected → `DokfinError::NotFound`, matching existing convention (exit code 2).
- `dokfin <domain> delete <id>` — sets `archived_at = datetime('now')`. 0 rows affected → `DokfinError::NotFound`.
- **Known limitation, accepted for v1:** COALESCE can't null out an already-set optional field (e.g. clearing a budget's `end_date` once set). No `--clear-<field>` escape hatch in this phase — add one if it turns out to matter.
- Domains touched: `src/cli/entity.rs`, `family.rs`, `budget.rs`, `goal.rs`, `chit.rs`, `portfolio.rs` (holding), `ledger.rs` (account, book) + corresponding `src/models/*.rs` functions.

## Frontend design (`web/`)

- `DomainPage.svelte`'s config gains two optional array fields, `updateCommand` and `deleteCommand` (same shape as the existing `createCommand`). A domain config without them keeps today's create+list-only behavior — so this rolls out per-domain, not as a flag day, and Tier 2/3 domains not covered by Phase 1 are unaffected.
- **No new UI pattern.** `DomainPage` already has an always-visible inline create-form; edit reuses it instead of introducing a modal/sheet, which would be a second, inconsistent interaction pattern for the same page. Tapping a `ListRow` populates that form with the row's current values and sets an `editingId` state:
  - Submit button reads "Save" instead of "Add", and calls `updateCommand` with `<editingId> --field ...` instead of `createCommand`.
  - A "Cancel" link appears, clearing `editingId` and resetting the form to create mode.
  - A "Delete" button appears next to Save, guarded by a native `confirm()` dialog (no custom confirm-modal component — the platform already has one) — on confirm, calls `deleteCommand`, resets the form, refreshes the list.
- `ListRow.svelte` gains an optional `onclick` prop (currently a static, non-interactive div) so `DomainPage` can wire row-tap-to-edit. Rows without a handler render exactly as they do today.
- The 8 domain config files (`configs/entity.js`, `family.js`, `budget.js`, `goal.js`, `chit.js`, `holding.js`, `ledger-account.js`, `ledger-book.js`) each get `updateCommand`/`deleteCommand` added, matching their existing `createCommand` shape (including the `arg: 'book'` override pattern already used for `book_id` fields).

## Testing

Per CLAUDE.md, all integration tests live in the single `tests/integration/mod.rs` binary target — no per-feature files. For each of the 8 domains, add cases following the existing create/list test pattern: update changes the field and is reflected in `get`/`list`; update on a nonexistent id exits 2; delete removes the row from `list` output; delete on an already-deleted or nonexistent id exits 2 (`NotFound`); a deleted book/account with existing entries doesn't break `ledger entry list`/`trial-balance` (proves the "always safe" soft-delete claim).

## Out of scope (repeat, for clarity)

- Any change to `entries`/`entry_lines` (ledger immutability holds).
- `insurance`, `loan`, `realestate` (no `create` yet — separate phase).
- Event/history tables (`chit_members`, `chit_auctions`, `expense_splits`, `budget_contributions`, `nav_history`).
- Restore/unarchive, "show archived" filter, `--clear-<field>` update flags.
