# DokFin Product Roadmap — User-Centric Design Spec

## Goal

Make DokFin usable by a Gujarati household (Shah Parivaar persona) within the first hour, without CLI knowledge or manual UUID entry. Fix broken runtime paths before adding breadth.

## User personas (priority order)

1. **Kokila (household CFO)** — setup, budgets, expense splits, Gujarati UI
2. **Bhupendra (kirana + HUF)** — multi-book net worth, chit funds, cross-book money
3. **Jay/Priya (younger)** — trip splits, settle-up
4. **Vipul (CA/investor)** — tax calculators, imports (already strong)
5. **AI agent / accountant** — deterministic CLI + integration tests

## Phases

| Phase | Name | Outcome |
|-------|------|---------|
| 0 | Trust | Fresh DB doesn't crash; demo household loadable in one command |
| 1 | First hour | Setup wizard, name pickers, richer home dashboard |
| 2 | Household loops | Expense split create, budget contribute UI, chit write paths |
| 3 | Money truth | Journal pickers, cross-book xfer create, bank reconcile MVP |
| 4+ | Depth | Aggregate reports, invoice web, corporate actions, encryption |

## Architecture decisions

- **CLI remains source of truth.** Web calls `/api/exec` — no duplicate business logic import from web.
- **One human UI:** `web/` + `dokfin serve`. Dash stays read-only legacy.
- **Schema matches running CLI code**, not divergent `demo/seed.sql` variants (seed updated to match).
- **TDD via integration tests** in `tests/integration/mod.rs` using `init_test_db()` / `dokfin()` helpers.

## Implementation plans (this roadmap)

| Plan file | Scope |
|-----------|-------|
| `2026-07-03-missing-schema-tables.md` | Phase 0 — DDL + tests for 3 broken tables |
| `2026-07-03-demo-seed-command.md` | Phase 0 — `config seed-demo` |
| `2026-07-03-web-first-hour.md` | Phase 1 — wizard, pickers, home dashboard |
| `2026-07-03-household-loops.md` | Phase 2 — expense create, budget/chit web + CLI |

## Out of scope (this roadmap)

- Bank reconciliation, cross-book xfer create, document encryption
- Corporate actions, succession, F&O depth
- Mobile PWA, cloud sync
- Replacing or extending Flask dash
