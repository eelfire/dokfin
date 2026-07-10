# Settings Page Design Spec

## Goal
A `/settings` page in the web UI consolidating scattered app-level controls (language, theme,
demo/reset, backup, snapshots) plus two new preferences (fiscal year start, household profile
edit) that currently have no home.

## Backend

### New table (`migrations/001_initial.sql`, appended at end)
```sql
CREATE TABLE IF NOT EXISTS settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    updated_at TEXT DEFAULT (datetime('now'))
);
```
Generic key/value store. Only `fiscal_year_start` is written today; future settings reuse the
same table without a schema change.

### CLI (`src/cli/config.rs`)
```
dokfin config set --fiscal-year-start <value>
dokfin config show
```
- `config set` upserts one row per provided flag (`INSERT ... ON CONFLICT(key) DO UPDATE SET
  value = excluded.value, updated_at = datetime('now')`). Matches the flag shape PLAN.md scenario
  12 already documents (`dokfin config set --fiscal-year-start "kartak-sud-1"`); adding a future
  setting means adding one more `Option<String>` flag to `ConfigSetArgs`, no new subcommand.
- `config show` returns `SELECT key, value FROM settings` as a flat JSON object via
  `format.write_raw_json` (e.g. `{"fiscal_year_start": "2024-11-01"}`, `{}` if nothing set).
- Storage only. Does **not** wire `fiscal_year_start` into report/date-range aggregation —
  that's a separate, larger effort tracked outside this spec.

### No backend changes
- Household profile reuses existing `entity get <id>` / `entity update <id> ...`.
- Language, theme, demo reset (`config init --force` / `config seed-demo --force`), backup
  (`backup create/list/restore/delete`), and snapshots (`snapshot ...`) already exist and are
  reused as-is.

### Tests (`tests/integration/mod.rs`)
- `test_config_set_and_show`: set `--fiscal-year-start`, assert `config show` round-trips it.
- `test_config_show_empty`: fresh DB, `config show` returns `{}`.
- `test_config_set_upsert`: set twice with different values, assert second write wins (one row).

## Frontend

### New `web/src/lib/SettingsPage.svelte`
Bespoke page (not `DomainPage`, which is list-shaped) with five sections:

1. **Language** — the `<select bind:value={$locale}>` currently in `App.svelte`'s `<header>`,
   moved here verbatim (same `locale`/`locales` store from `i18n.js`). Header loses the dropdown.
2. **Appearance** — light/dark buttons. On click: set `document.documentElement.dataset.theme`
   and `localStorage.setItem('theme', ...)`. `main.js` reads `localStorage.getItem('theme')` on
   boot and applies it before mount (falls back to the `light` already hardcoded in
   `index.html`). Pico v2 (loaded via CDN in `index.html`) ships a full dark palette keyed off
   `data-theme` — no new CSS framework, no per-component dark-mode work for anything already
   styled through Pico's own variables (`--pico-*`).
   - `design-tokens.css` gets a `:root[data-theme="dark"]` block overriding the custom
     `--neutral-900/500/300/200/50` tokens (used directly by ~10 components: `ListRow`,
     `HeroStat`, `BottomSheet`, `Home`, `QuickActionGrid`, `AddExpenseSheet`, `ContributeSheet`,
     `SplitBillSheet`, `ChipPicker`, `AmountInput`) so borders/muted text stay legible in dark
     mode.
   - Out of scope: reworking the pastel category-accent pairs (`--accent-expense-bg` /
     `--accent-expense`, etc. — 8 pairs). Left as-is; cosmetically not fully "dark" but
     functionally readable. Flagged here rather than fixed, since fixing means picking 8 new
     dark-safe pairs, a design pass beyond "add a theme toggle."
3. **Household profile** — on mount: `family list` → find row where `relation === 'self'` →
   `entity get <entity_id>` to prefill `name`/`pan`/`aadhaar`/`dob` into local form state; submit
   calls `entity update <id> --name ... --pan ... --aadhaar ... --dob ...` (only changed/non-empty
   fields, mirroring `DomainPage`'s existing submit-field-filtering logic). If no `relation ===
   'self'` row exists (fresh DB before Setup has run), render a message + link to `/setup`
   instead of a form.
4. **Fiscal year** — one text input bound to `fiscal_year_start`, prefilled from `config show` on
   mount, saved via `config set --fiscal-year-start <value>` on submit.
5. **Data & backup** — plain links (`navigate('/setup')`, `navigate('/backup')`,
   `navigate('/snapshot')`) to the existing, unmodified pages.

### Nav changes (`App.svelte`)
- Add `'/settings': { settings: true, navKey: 'nav.settings', icon: Settings }` to `pages`, and a
  matching `{:else if current.settings}<SettingsPage />` branch in the router `{#if}` chain.
- Replace the `group.admin` sidebar group (`paths: ['/setup', '/snapshot', '/backup']`) with
  `{ labelKey: 'group.admin', paths: ['/settings'] }`.
- `/setup`, `/backup`, `/snapshot` stay registered in `pages` (routing/deep-links keep working,
  and Settings' links target them) but drop out of the sidebar `groups` array — reachable only
  via Settings or a direct URL from here on.
- Remove the `<select bind:value={$locale}>` block from `<header>` in `App.svelte`.

### i18n
New keys in `en.json`, `gu.json`, `hi.json`: `nav.settings`, `settings.title`,
`settings.language`, `settings.appearance`, `settings.appearance.light`,
`settings.appearance.dark`, `settings.profile`, `settings.profile.no_self_entity`,
`settings.fiscal_year`, `settings.fiscal_year.label`, `settings.data`,
`settings.data.setup`/`.backup`/`.snapshot`, plus reuse of existing `action.save` / `common.loading`
/ `error.required`.

## Out of Scope
- Wiring `fiscal_year_start` into report/P&L/balance-sheet date-range logic.
- Encryption/vault key management (no `age` integration exists anywhere in the app today).
- Notification preferences (no delivery channel exists — only a CLI query for upcoming document
  reminders).
- Dark-mode-safe category accent colors (8 pairs left as light pastels).
- Editing entities other than the self entity (general entity/family management stays on
  `/entity` and `/family`).
