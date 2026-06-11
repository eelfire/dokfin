# Net Worth History Implementation Spec

> **Goal:** Add the ability to manually snapshot net worth (full category breakdown) and view history/trends/deltas over time.

> **Architecture:** A `net_worth_snapshots` table stores each snapshot as JSON breakdown + computed totals. The existing `reports::networth::calculate()` function generates the data to snapshot. A new `dokfin snapshot` CLI subcommand provides create/read/compare/delete operations.

> **Scope:** Manual snapshots only, global scope (all books/entities), full category breakdown as JSON.

---

## Data Model

### New table: `net_worth_snapshots`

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

`breakdown` stores the full JSON output from `reports::networth::calculate()` — the same structure returned today with `assets` (bank_balances, gold, properties, fixed_deposits, stocks, mutual_funds, ppf_accounts) and liabilities (journal liabilities, loans).

`total_assets`, `total_liabilities`, `net_worth` are extracted into columns for fast queries and sorting without parsing JSON.

`label` is an optional user-provided tag (e.g., "Before Diwali 2025", "After bonus").

### Migration

Add a migration file `migrations/002_networth_snapshots.sql` with the `CREATE TABLE` statement.

---

## CLI Surface

```
dokfin snapshot take       [--label <LABEL>]
dokfin snapshot list       [--limit <N>]
dokfin snapshot get <ID>
dokfin snapshot history    [--limit <N>]
dokfin snapshot delta <ID1> <ID2>
dokfin snapshot delete <ID>
```

### Output formats

All commands respect the global `--output` flag (json, csv, table). JSON is default.

- `take` — returns the snapshot ID and the full breakdown
- `list` — returns id, taken_at, label, total_assets, total_liabilities, net_worth for each snapshot
- `get` — returns the full snapshot including breakdown
- `history` — same fields as `list`, plus a `growth_pct` field (change from prior snapshot)
- `delta` — side-by-side comparison of two snapshots, showing category-level changes (absolute and percentage)
- `delete` — confirmation required, returns deleted ID

---

## Implementation

### Files to create

| File | Purpose |
|------|---------|
| `migrations/002_networth_snapshots.sql` | DDL for new table |
| `src/models/snapshot.rs` | Snapshot model, create/read/list/delete DB functions |
| `src/cli/snapshot.rs` | CLI subcommand definitions |
| `tests/integration/snapshot.rs` | Integration tests |

### Files to modify

| File | Purpose |
|------|---------|
| `migrations/mod.rs` (or wherever migrations are registered) | Register 002 migration |
| `src/models/mod.rs` | Add `pub mod snapshot;` |
| `src/cli/mod.rs` | Add `mod snapshot;` and register `Snapshot` subcommand |
| `src/lib.rs` | Add `pub mod` if needed |

### Key detail: snapshot data generation

`snapshot take` calls the existing `reports::networth::calculate(conn, None, None)` — passing `None` for both `book_id` and `date` to get the global, current-timestamp snapshot. The returned JSON becomes the `breakdown` column. Extract `total_assets`, `total_liabilities`, `net_worth` from the JSON for the numeric columns.

### Key detail: delta computation

`snapshot delta <ID1> <ID2>` parses both breakdowns and computes per-category diffs:

```
Assets:
  Bank balances:  ₹X → ₹Y  (+₹Z / +W%)
  Gold:           ₹X → ₹Y  ...
  Properties:     ₹X → ₹Y  ...
  Fixed deposits: ₹X → ₹Y  ...
  Stocks:         ₹X → ₹Y  ...
  Mutual funds:   ₹X → ₹Y  ...
  PPF:            ₹X → ₹Y  ...

Liabilities:
  Journal:        ₹X → ₹Y  ...
  Loans:          ₹X → ₹Y  ...

Net worth:        ₹X → ₹Y  (+₹Z / +W%)
```

---

## Testing

### Integration tests

1. `test_snapshot_take_empty` — snapshot an empty database, verify breakdown has zeroes and empty arrays
2. `test_snapshot_take_with_data` — seed ledger entries, holdings, gold, properties; take snapshot; verify correct totals and breakdown categories exist
3. `test_snapshot_list` — take 3 snapshots, list them, verify order is by taken_at DESC
4. `test_snapshot_list_limit` — take 5, list with --limit 2, verify 2 returned
5. `test_snapshot_get` — take snapshot, get by ID, verify full breakdown matches
6. `test_snapshot_get_not_found` — get nonexistent ID, verify error message
7. `test_snapshot_history` — take 3 snapshots with decreasing values, verify history shows growth_pct correctly
8. `test_snapshot_delta` — take 2 snapshots with known differences, verify delta output has correct per-category absolute and percentage changes
9. `test_snapshot_delta_same_id` — delta with same ID twice should error
10. `test_snapshot_delete` — take snapshot, delete it, verify get returns not found
11. `test_snapshot_label` — take with label, verify label stored and returned

---

## Out of Scope

- Automatic/cron-based snapshots
- Per-book per-entity snapshots
- Snapshot diff against "current" live data (only stored-vs-stored)
- Charts/graphs in dashboard (the dash can read the table directly)
