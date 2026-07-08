# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project

DokFin (દોક્ફીન) — a CLI-first "everything finance" tool for Gujarati households: double-entry ledger, investment portfolio, loans, insurance, tax, real estate, family expense-splitting, etc. Design axiom (from `PLAN.md`): **CLI-first because an AI agent can TDD against deterministic text I/O; a GUI cannot.** No interactive prompts by default — everything is flags/args in, JSON/CSV/table out. Data lives locally in SQLite at `~/.dokfin/dokfin.db`.

There's a secondary read-only Flask dashboard in `dash/` that renders the same SQLite DB for human viewing — it has no write paths and isn't part of the CLI's correctness story.

## Commands

```bash
cargo build                                    # build the dokfin binary
cargo test                                      # run the integration test suite
cargo test test_entity_create_and_list          # run a single test by name
cargo run -- <args>                             # run the CLI, e.g. cargo run -- entity list
cargo clippy
cargo fmt
```

All integration tests live in the single binary target `tests/integration/mod.rs` (declared in `Cargo.toml` as `[[test]] name = "integration"`) — there are no per-feature test files. Tests drive the compiled `dokfin` binary via `assert_cmd`, each pointed at an isolated `tempdir()` database via `-D <path>` (see the `dokfin()`/`init_test_db()` helpers at the top of that file). Never test against `~/.dokfin/dokfin.db`.

The Python dashboard (`dash/`) is a separate uv-managed project, unrelated to the Rust build:
```bash
cd dash && uv run main.py        # or: flask --app dashboard run
```

## Architecture

**Layering:** `src/cli/*.rs` (clap argument parsing, one module per domain) → `src/models/*.rs` or inline SQL in the cli handler (persistence) → `src/core/db.rs` (schema bootstrap) over a single `rusqlite::Connection`. `src/main.rs` matches on the top-level `Commands` enum (defined in `src/cli/mod.rs`) and dispatches to each module's `run(subcommand, &format, &conn)`. There's no service/repository abstraction — CLI handlers talk to SQLite directly via inline parameterized queries, sometimes through a `models::*` helper, sometimes not. Both patterns coexist; follow whichever a given domain already uses.

**Schema:** the entire schema is one file, `migrations/001_initial.sql`, loaded via `include_str!` and executed as one `execute_batch` in `core::db::initialize` on every startup (idempotent `CREATE TABLE IF NOT EXISTS`). There is no migration framework — schema changes mean editing that one file directly. New tables get added to the *end* of the file as the corresponding feature lands (see git history: `sip_configs`/`nav_history`, `retirement_plans`, `net_worth_snapshots` were each added in their own commit alongside the feature).

**Known schema gap:** several CLI/model code paths reference tables that were never added to `migrations/001_initial.sql` and currently fail at runtime with `no such table: ...`. `chit_funds`/`chit_members`/`chit_auctions` (`src/models/chit.rs`) and `expense_splits`/`expense_split_lines` (`src/models/expense_split.rs`) were added when the web UI started using them. Still missing: `budget_contributions` (`src/cli/budget.rs`), `cross_book_refs` (`src/cli/ledger.rs`), `asset_pledges` (`src/cli/portfolio.rs`). These compile fine (rusqlite doesn't validate SQL at compile time) but throw at execution. If you touch any of these features, add the missing `CREATE TABLE` to `migrations/001_initial.sql` first.

**Output format:** every command supports `-f/--format json|csv|table` (global flag on `Cli` in `src/cli/mod.rs`, default `json`) via `core::output::OutputFormat`. Always emit through `OutputFormat::write`/`write_single`/`write_message`/`write_raw_json` rather than hand-rolled `println!`, so all three formats stay consistent. JSON is the default and is what the integration tests parse.

**Errors:** domain errors go through `core::errors::DokfinError` (`thiserror`), each variant mapped to a specific process exit code via `DokfinError::exit_code()` (1 = invalid input, 2 = not-found/already-exists/constraint violation, 3 = everything else including raw `anyhow`/IO/DB errors). `main.rs` downcasts the top-level `anyhow::Result` error to `DokfinError` to pick the exit code — tests assert on these codes (e.g. duplicate-create asserts exit code `2`).

**Ledger invariants:** `core::journal::create_entry` is the only path that should insert into `entries`/`entry_lines`. It enforces double-entry balance (debit total == credit total within float epsilon) and validates referenced `book_id`/`account_id` exist, all inside one transaction. Entries are meant to be append-only/immutable per `PLAN.md`'s "Journal immutability" principle — corrections should be modeled as reversal entries, not edits to existing rows.

**`config init` is special-cased** in `main.rs` before the DB connection is opened/initialized, so it can create a fresh database from nothing; every other command requires `db::initialize` to have already run against an existing or auto-created `~/.dokfin/dokfin.db` (or the `-D` override path).

## Gujarati-domain context

Several modules model India/Gujarat-specific financial instruments directly: chit funds (rotating savings pools — auctions, member dividends), PPF (Public Provident Fund — 15-year lockable account with extension/contribution lifecycle), SIP/NAV tracking for mutual funds, EPFO and Zerodha statement parsers (`src/parsers/`), GST invoicing, and TDS sections on journal lines. When extending these, check `PLAN.md` for the originally intended command shape before inventing new flag names — it documents the full intended CLI surface per module even where implementation lags behind.
