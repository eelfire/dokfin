# Settings Page Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add a `/settings` page to the DokFin web UI consolidating language, theme, household profile, fiscal year, and data/backup controls, backed by a minimal new `config set`/`config show` CLI surface.

**Architecture:** A new `settings` key/value table + two new `dokfin config` subcommands (`set`, `show`) provide durable storage for app-level preferences that don't fit any existing domain table. The web side gets one new bespoke page, `SettingsPage.svelte` (not the generic `DomainPage`, which is list-shaped and doesn't fit a single-record preferences page), reusing existing components (`ChipPicker`, `PageHeader`) and CLI commands (`entity get/update`, `family list`, `backup`, `snapshot`) wherever they already exist.

**Tech Stack:** Rust (clap, rusqlite, serde_json) for the backend; Svelte 5 + Pico CSS v2 (already loaded via CDN, ships a built-in dark palette) for the frontend. No new dependencies anywhere.

## Global Constraints

- Every CLI command emits output through `OutputFormat::write`/`write_single`/`write_message`/`write_raw_json` — never hand-rolled `println!` (per `CLAUDE.md`).
- `config set --fiscal-year-start` / `config show` only persist the value. They do **not** wire `fiscal_year_start` into report/P&L/balance-sheet date-range aggregation — that's explicitly out of scope (per the approved design spec, `docs/superpowers/specs/2026-07-10-settings-page-design.md`).
- No new npm or cargo dependencies. Theme toggling reuses Pico v2's built-in `data-theme="dark"` palette (already loaded in `web/index.html`); the household profile and fiscal-year forms reuse existing Svelte components and CSS classes (`ChipPicker`, `.field-row`, `.error`, `.success`, `.muted`).
- All three locale files (`web/src/locales/en.json`, `gu.json`, `hi.json`) must stay in sync — add every new i18n key to all three in the same task that introduces the UI text using it. (Verified today: all three currently have exactly the same 242 keys.)
- There is no JS test framework in `web/` (`package.json` has no test script, no vitest/playwright installed). Frontend tasks are verified by running `dokfin serve` + `cd web && npm run dev` and exercising the page in a browser — not by writing new automated JS tests.
- Rust integration tests all live in the single binary target `tests/integration/mod.rs`, using the existing `dokfin()`/`init_test_db()` helpers at the top of that file. Never point tests at `~/.dokfin/dokfin.db`.

---

## Task 1: `settings` table + `config set`/`config show` backend

**Files:**
- Modify: `migrations/001_initial.sql` (append table at end of file, after `asset_pledges`)
- Modify: `src/cli/config.rs` (add `Set`/`Show` subcommands; refactor `Init`/`SeedDemo` bodies into helpers shared by a new `run_with_conn`)
- Modify: `src/cli/mod.rs:126` (`dispatch()`'s `Commands::Config` arm)
- Modify: `src/main.rs` (restrict the pre-init bypass to `Init`/`SeedDemo` only)
- Test: `tests/integration/mod.rs` (append 3 new tests)

**Interfaces:**
- Consumes: `crate::core::output::OutputFormat::write_message`/`write_raw_json` (existing, `src/core/output.rs`); `crate::core::db::initialize` (existing, `src/core/db.rs`).
- Produces: CLI commands `dokfin config set --fiscal-year-start <value>` and `dokfin config show` (returns a flat JSON object, e.g. `{"fiscal_year_start": "2024-11-01"}`, or `{}` if nothing set). `pub fn run_with_conn(cmd: ConfigSubCmd, format: &OutputFormat, conn: &rusqlite::Connection, out: &mut dyn std::io::Write) -> anyhow::Result<()>` in `src/cli/config.rs`, used by Task 4's frontend work via the existing `/api/exec` → `dispatch()` path (no new web endpoint needed).

- [ ] **Step 1: Write the failing tests**

Open `tests/integration/mod.rs` and add these three tests at the end of the file:

```rust
#[test]
fn test_config_set_and_show() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["config", "set", "--fiscal-year-start", "2024-11-01"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["config", "show"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());

    let settings: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(settings["fiscal_year_start"], "2024-11-01");
}

#[test]
fn test_config_show_empty() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["config", "show"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());

    let settings: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(settings, serde_json::json!({}));
}

#[test]
fn test_config_set_upsert() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["config", "set", "--fiscal-year-start", "2024-04-01"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["config", "set", "--fiscal-year-start", "2024-11-01"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["config", "show"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());

    let settings: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(settings, serde_json::json!({"fiscal_year_start": "2024-11-01"}));
}
```

- [ ] **Step 2: Run the tests to verify they fail**

Run: `cargo test test_config_set_and_show test_config_show_empty test_config_set_upsert`
Expected: FAIL — clap rejects `set`/`show` as unrecognized subcommands (exit code non-zero), since `ConfigSubCmd` doesn't have those variants yet.

- [ ] **Step 3: Add the `settings` table**

Open `migrations/001_initial.sql`, go to the end of the file (after the `asset_pledges` table), and append:

```sql

CREATE TABLE IF NOT EXISTS settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    updated_at TEXT DEFAULT (datetime('now'))
);
```

- [ ] **Step 4: Rewrite `src/cli/config.rs`**

Replace the full contents of `src/cli/config.rs` with:

```rust
use clap::{Args, Subcommand};
use crate::core::output::OutputFormat;
use crate::core::db;

#[derive(Args)]
pub struct ConfigCmd {
    #[command(subcommand)]
    pub subcommand: ConfigSubCmd,
}

#[derive(Subcommand, Clone)]
pub enum ConfigSubCmd {
    #[command(about = "Initialize new dokfin database")]
    Init(ConfigInitArgs),

    #[command(about = "Load Shah Parivaar demo database")]
    SeedDemo(ConfigSeedDemoArgs),

    #[command(about = "Set a configuration value")]
    Set(ConfigSetArgs),

    #[command(about = "Show current configuration values")]
    Show,
}

#[derive(Args, Clone)]
pub struct ConfigInitArgs {
    #[arg(long, default_value_t = false)]
    pub force: bool,
}

#[derive(Args, Clone)]
pub struct ConfigSeedDemoArgs {
    #[arg(long, default_value_t = false)]
    pub force: bool,
}

#[derive(Args, Clone)]
pub struct ConfigSetArgs {
    #[arg(long)]
    pub fiscal_year_start: Option<String>,
}

impl Default for ConfigInitArgs {
    fn default() -> Self { Self { force: false } }
}

impl Default for ConfigSeedDemoArgs {
    fn default() -> Self { Self { force: false } }
}

// `Init`/`SeedDemo` create or replace the database file itself, so they must run
// before any connection exists — main.rs calls this fn directly, before opening one.
// `Set`/`Show` operate on an already-open, already-initialized connection instead;
// they're only reachable through `run_with_conn` (see dispatch() in cli/mod.rs).
pub fn run(cmd: ConfigSubCmd, format: &OutputFormat, out: &mut dyn std::io::Write) -> anyhow::Result<()> {
    match cmd {
        ConfigSubCmd::Init(args) => run_init(args, format, out),
        ConfigSubCmd::SeedDemo(args) => run_seed_demo(args, format, out),
        ConfigSubCmd::Set(_) | ConfigSubCmd::Show => {
            unreachable!("Config::Set/Show require an open connection; use run_with_conn")
        }
    }
}

pub fn run_with_conn(
    cmd: ConfigSubCmd,
    format: &OutputFormat,
    conn: &rusqlite::Connection,
    out: &mut dyn std::io::Write,
) -> anyhow::Result<()> {
    match cmd {
        ConfigSubCmd::Init(args) => run_init(args, format, out),
        ConfigSubCmd::SeedDemo(args) => run_seed_demo(args, format, out),
        ConfigSubCmd::Set(args) => {
            if let Some(v) = &args.fiscal_year_start {
                conn.execute(
                    "INSERT INTO settings (key, value, updated_at) VALUES ('fiscal_year_start', ?1, datetime('now')) \
                     ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = datetime('now')",
                    rusqlite::params![v],
                )?;
            }
            format.write_message(out, "Settings updated")?;
            Ok(())
        }
        ConfigSubCmd::Show => {
            let mut stmt = conn.prepare("SELECT key, value FROM settings")?;
            let rows = stmt.query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })?;
            let mut map = serde_json::Map::new();
            for row in rows {
                let (key, value) = row?;
                map.insert(key, serde_json::Value::String(value));
            }
            format.write_raw_json(out, &serde_json::Value::Object(map))?;
            Ok(())
        }
    }
}

fn run_init(args: ConfigInitArgs, format: &OutputFormat, out: &mut dyn std::io::Write) -> anyhow::Result<()> {
    let db_path = crate::get_db_path();

    if db_path.exists() && !args.force {
        format.write_message(out, &format!("Database already exists at {}", db_path.display()))?;
        return Ok(());
    }

    if let Some(parent) = db_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let conn = crate::get_connection()?;
    db::initialize(&conn)?;

    format.write_message(out, &format!("Database initialized at {}", db_path.display()))?;
    Ok(())
}

fn run_seed_demo(args: ConfigSeedDemoArgs, format: &OutputFormat, out: &mut dyn std::io::Write) -> anyhow::Result<()> {
    let db_path = crate::get_db_path();

    if db_path.exists() && !args.force {
        format.write_message(out, &format!(
            "Database already exists at {}. Pass --force to overwrite.",
            db_path.display()
        ))?;
        return Ok(());
    }

    if let Some(parent) = db_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    if db_path.exists() {
        std::fs::remove_file(&db_path)?;
    }

    let conn = rusqlite::Connection::open(&db_path)?;
    db::initialize(&conn)?;
    conn.execute_batch(include_str!("../../demo/seed.sql"))?;

    format.write_message(out, &format!("Demo database loaded at {}", db_path.display()))?;
    Ok(())
}
```

This is a refactor of the existing `Init`/`SeedDemo` bodies (moved verbatim into `run_init`/`run_seed_demo` helpers, unchanged logic) plus the new `Set`/`Show` handling in `run_with_conn`.

- [ ] **Step 5: Wire `run_with_conn` into `dispatch()`**

In `src/cli/mod.rs`, find this line (around line 126):

```rust
        Commands::Config(cmd) => config::run(cmd.subcommand, format, out),
```

Replace it with:

```rust
        Commands::Config(cmd) => config::run_with_conn(cmd.subcommand, format, conn, out),
```

- [ ] **Step 6: Restrict main.rs's pre-init bypass to `Init`/`SeedDemo`**

In `src/main.rs`, change the import line:

```rust
use dokfin::cli::{dispatch, Cli, Commands};
```

to:

```rust
use dokfin::cli::{config::ConfigSubCmd, dispatch, Cli, Commands};
```

Then find:

```rust
    if let Commands::Config(ref cmd) = cli.command {
        return dokfin::cli::config::run(cmd.subcommand.clone(), &format, &mut stdout);
    }
```

Replace it with:

```rust
    if let Commands::Config(ref cmd) = cli.command {
        if matches!(cmd.subcommand, ConfigSubCmd::Init(_) | ConfigSubCmd::SeedDemo(_)) {
            return dokfin::cli::config::run(cmd.subcommand.clone(), &format, &mut stdout);
        }
    }
```

`config set`/`config show` now fall through to the normal flow below (open connection, `db::initialize`, `dispatch()`), so the `settings` table always exists before they run — same as every other domain command.

- [ ] **Step 7: Run the new tests, and the existing config tests, to verify they pass**

Run: `cargo test test_config`
Expected: PASS for `test_config_init`, `test_config_seed_demo_networth`, `test_config_seed_demo_budget_contributions_and_chit`, `test_config_set_and_show`, `test_config_show_empty`, `test_config_set_upsert`.

- [ ] **Step 8: Run the full test suite to check for regressions**

Run: `cargo test`
Expected: PASS (no regressions — Init/SeedDemo behavior and call sites are unchanged, only extracted into helper functions).

- [ ] **Step 9: Commit**

```bash
git add migrations/001_initial.sql src/cli/config.rs src/cli/mod.rs src/main.rs tests/integration/mod.rs
git commit -m "feat(config): add settings table and config set/show commands"
```

---

## Task 2: Settings page foundation — language, theme, nav wiring

**Files:**
- Create: `web/src/lib/theme.js`
- Create: `web/src/lib/SettingsPage.svelte`
- Modify: `web/src/App.svelte`
- Modify: `web/src/design-tokens.css`
- Modify: `web/src/app.css` (remove now-dead `header select` rule)
- Modify: `web/src/main.js`
- Modify: `web/src/locales/en.json`, `web/src/locales/gu.json`, `web/src/locales/hi.json`

**Interfaces:**
- Consumes: `locale`/`locales`/`t` from `web/src/lib/i18n.js` (existing); `ChipPicker.svelte`, `PageHeader.svelte` (existing, unmodified); `navigate` from `web/src/lib/router.js` (existing).
- Produces: `export const theme` (a Svelte writable store, values `'light'` or `'dark'`) from `web/src/lib/theme.js`, importable by any component; default-exported `SettingsPage.svelte` component (no props) mounted at route `/settings`; `pages['/settings']` and `current.settings` branch in `App.svelte`, consumed by Tasks 3–5 which only edit `SettingsPage.svelte`.

- [ ] **Step 1: Create the theme store**

Create `web/src/lib/theme.js`:

```js
import { writable } from 'svelte/store'

// Mirrors i18n.js's locale store: persists to localStorage, and (since Svelte stores
// invoke subscribers immediately on subscribe) applying the saved value happens just by
// importing this module for its side effect — see main.js.
const saved = typeof localStorage !== 'undefined' ? localStorage.getItem('theme') : null

export const theme = writable(saved === 'dark' ? 'dark' : 'light')

theme.subscribe((v) => {
  if (typeof document !== 'undefined') document.documentElement.dataset.theme = v
  if (typeof localStorage !== 'undefined') localStorage.setItem('theme', v)
})
```

- [ ] **Step 2: Apply the saved theme before the app mounts**

Read `web/src/main.js` (current contents):

```js
import { mount } from 'svelte'
import './app.css'
import App from './App.svelte'

const app = mount(App, {
  target: document.getElementById('app'),
})

export default app
```

Replace with:

```js
import { mount } from 'svelte'
import './app.css'
import './lib/theme.js'
import App from './App.svelte'

const app = mount(App, {
  target: document.getElementById('app'),
})

export default app
```

- [ ] **Step 3: Add dark-mode overrides for the custom neutral tokens**

Read `web/src/design-tokens.css` (current contents — a single `:root { ... }` block with `--neutral-*`, `--positive`/`--negative`, `--accent-*`, radius and spacing tokens).

Append at the end of the file:

```css

/* Pico v2 (loaded in index.html) ships its own dark palette keyed off data-theme, which
   covers all --pico-* driven chrome automatically. These overrides only cover our custom
   --neutral-* tokens, used directly (not through Pico vars) by ListRow, HeroStat,
   BottomSheet, Home, QuickActionGrid, AddExpenseSheet, ContributeSheet, SplitBillSheet,
   ChipPicker, and AmountInput — without this block their borders/muted text would stay
   light-mode colored against a dark background.
   ponytail: the --accent-*-bg/--accent-* pastel category-color pairs (8 of them) are left
   as-is — cosmetically not fully "dark" but functionally readable; picking 8 new dark-safe
   pairs is a design pass beyond "add a theme toggle," add if it's ever raised as a problem. */
:root[data-theme="dark"] {
  --neutral-900: #F4F4F5;
  --neutral-500: #A1A1AA;
  --neutral-300: #71717A;
  --neutral-200: #3F3F46;
  --neutral-50: #27272A;
}
```

- [ ] **Step 4: Remove the now-dead `header select` CSS rule**

The language `<select>` is moving out of `<header>` in Step 6 below, so its dedicated CSS rule becomes dead code. Read `web/src/app.css` and find:

```css
header select {
  width: auto;
  margin: 0;
}
```

Delete this block.

- [ ] **Step 5: Create `SettingsPage.svelte`**

Create `web/src/lib/SettingsPage.svelte`:

```svelte
<script>
  import { t, locale, locales } from './i18n'
  import { theme } from './theme.js'
  import PageHeader from './PageHeader.svelte'
  import ChipPicker from './ChipPicker.svelte'
  import { Settings, Sun, Moon } from 'lucide-svelte'
</script>

<section>
  <PageHeader icon={Settings} titleKey="settings.title" />

  <div class="settings-section">
    <h3>{$t('settings.language')}</h3>
    <select bind:value={$locale} aria-label={$t('settings.language')}>
      {#each locales as l (l.code)}
        <option value={l.code}>{l.label}</option>
      {/each}
    </select>
  </div>

  <div class="settings-section">
    <h3>{$t('settings.appearance')}</h3>
    <ChipPicker
      bind:value={$theme}
      options={[
        { id: 'light', label: $t('settings.appearance.light'), icon: Sun },
        { id: 'dark', label: $t('settings.appearance.dark'), icon: Moon },
      ]}
    />
  </div>
</section>

<style>
  .settings-section {
    margin-bottom: var(--space-8);
  }
  .settings-section h3 {
    font-size: 0.95rem;
    margin-bottom: var(--space-2);
  }
</style>
```

(Tasks 3–5 each add one more `.settings-section` block before `</section>`, plus matching `<script>` additions.)

- [ ] **Step 6: Wire `/settings` into `App.svelte` and remove the header language select**

Read `web/src/App.svelte`. Make these five edits:

**6a.** In the icon import line, add `Settings`:

```js
  import { Home as HomeIcon, FilePlus2, Sparkles, LayoutGrid, Wallet, ShoppingCart, Receipt, HandCoins, PieChart } from 'lucide-svelte'
```
→
```js
  import { Home as HomeIcon, FilePlus2, Sparkles, LayoutGrid, Wallet, ShoppingCart, Receipt, HandCoins, PieChart, Settings } from 'lucide-svelte'
```

**6b.** Below the `ImportPage` import, add the new page import:

```js
  import ImportPage from './lib/ImportPage.svelte'
```
→
```js
  import ImportPage from './lib/ImportPage.svelte'
  import SettingsPage from './lib/SettingsPage.svelte'
```

**6c.** In the `pages` map, add a `/settings` entry right after `/more`:

```js
    '/more': { more: true, navKey: 'nav.more', icon: LayoutGrid },
```
→
```js
    '/more': { more: true, navKey: 'nav.more', icon: LayoutGrid },
    '/settings': { settings: true, navKey: 'nav.settings', icon: Settings },
```

**6d.** In the `groups` array, replace the admin group's paths (this is also where `/setup`, `/snapshot`, `/backup` drop out of the sidebar — they stay registered in `pages` above, so they're still reachable by URL and by the links Task 5 adds inside Settings):

```js
    { labelKey: 'group.admin', paths: ['/setup', '/snapshot', '/backup'] },
```
→
```js
    { labelKey: 'group.admin', paths: ['/settings'] },
```

**6e.** In the router `{#if}` chain inside `<main>`, add a branch before the final `{:else}`:

```svelte
      {:else if current.budgetStatus}
        <BudgetStatusPage />
      {:else}
```
→
```svelte
      {:else if current.budgetStatus}
        <BudgetStatusPage />
      {:else if current.settings}
        <SettingsPage />
      {:else}
```

**6f.** Change the `i18n` import (drop `locale`/`locales`, now only used inside `SettingsPage.svelte`) and remove the header `<select>`:

```js
  import { t, locale, locales } from './lib/i18n'
```
→
```js
  import { t } from './lib/i18n'
```

```svelte
  <header>
    <strong>{$t('app.title')}</strong>
    <select bind:value={$locale} aria-label="Language">
      {#each locales as l (l.code)}
        <option value={l.code}>{l.label}</option>
      {/each}
    </select>
  </header>
```
→
```svelte
  <header>
    <strong>{$t('app.title')}</strong>
  </header>
```

- [ ] **Step 7: Add i18n keys to all three locale files**

In `web/src/locales/en.json`, find the closing `}` and insert these keys just before it (add a comma after the preceding last key, `"action.import": "Import"`):

```json
  "action.import": "Import",
  "nav.settings": "Settings",
  "settings.title": "Settings",
  "settings.language": "Language",
  "settings.appearance": "Appearance",
  "settings.appearance.light": "Light",
  "settings.appearance.dark": "Dark"
```

In `web/src/locales/gu.json`, same position (after `"action.import": "ઇમ્પોર્ટ કરો"`):

```json
  "action.import": "ઇમ્પોર્ટ કરો",
  "nav.settings": "સેટિંગ્સ",
  "settings.title": "સેટિંગ્સ",
  "settings.language": "ભાષા",
  "settings.appearance": "થીમ",
  "settings.appearance.light": "લાઇટ",
  "settings.appearance.dark": "ડાર્ક"
```

In `web/src/locales/hi.json`, same position (after `"action.import": "इम्पोर्ट करें"`):

```json
  "action.import": "इम्पोर्ट करें",
  "nav.settings": "सेटिंग्स",
  "settings.title": "सेटिंग्स",
  "settings.language": "भाषा",
  "settings.appearance": "थीम",
  "settings.appearance.light": "लाइट",
  "settings.appearance.dark": "डार्क"
```

- [ ] **Step 8: Verify manually**

Run: `cargo build && cargo run -- config init --force` (creates a fresh DB at the default `~/.dokfin/dokfin.db` — or pass `-D <path>` to use a scratch DB instead if you don't want to touch the real one).
Run in one terminal: `cargo run -- serve` (defaults to port 5000).
Run in another terminal: `cd web && npm run dev`, then open the printed URL (typically `http://localhost:5173`).

Check:
- The sidebar's "Admin" group now shows a single "Settings" entry (no more separate Setup/Snapshot/Backup entries there).
- Clicking it navigates to `/settings` and shows "Settings" as the page title, a Language section (dropdown still switches `en`/`gu`/`hi` and the whole UI's text updates), and an Appearance section with Light/Dark chips.
- Clicking "Dark" flips the whole app to Pico's dark palette immediately; reloading the page keeps dark mode (persisted via `localStorage`).
- The header no longer shows the language dropdown.
- Navigating directly to `#/setup`, `#/backup`, or `#/snapshot` (typed into the URL bar) still works — those pages are unchanged, just no longer in the sidebar.

- [ ] **Step 9: Commit**

```bash
git add web/src/lib/theme.js web/src/lib/SettingsPage.svelte web/src/App.svelte web/src/design-tokens.css web/src/app.css web/src/main.js web/src/locales/en.json web/src/locales/gu.json web/src/locales/hi.json
git commit -m "feat(web): add settings page with language and theme sections"
```

---

## Task 3: Household profile section

**Files:**
- Modify: `web/src/lib/SettingsPage.svelte`
- Modify: `web/src/locales/en.json`, `web/src/locales/gu.json`, `web/src/locales/hi.json`

**Interfaces:**
- Consumes: `exec` from `web/src/lib/api.js` (existing); CLI commands `family list` (returns rows with `relation`/`entity_id` fields — `src/cli/family.rs`), `entity get <id>` (returns `{id, name, type, pan, aadhaar, dob, status, dod, parent_entity_id, created_at}` — `src/cli/entity.rs` / `src/models/entity.rs`), `entity update <id> --name .. --pan .. --aadhaar .. --dob ..` (existing).
- Produces: nothing consumed by later tasks (self-contained section).

- [ ] **Step 1: Add profile state and load/save logic to `SettingsPage.svelte`**

In the `<script>` block, add the `exec` import and the profile logic:

```js
  import { t, locale, locales } from './i18n'
  import { theme } from './theme.js'
  import { exec } from './api'
  import { navigate } from './router.js'
  import PageHeader from './PageHeader.svelte'
  import ChipPicker from './ChipPicker.svelte'
  import { Settings, Sun, Moon } from 'lucide-svelte'

  // null = still loading, false = no self entity yet (fresh DB, Setup not run), object = loaded
  let selfEntity = $state(null)
  let profileForm = $state({ name: '', pan: '', aadhaar: '', dob: '' })
  let profileError = $state('')
  let profileSaving = $state(false)
  let profileSaved = $state(false)

  async function loadProfile() {
    try {
      const members = await exec(['family', 'list'])
      const self = Array.isArray(members) ? members.find((m) => m.relation === 'self') : null
      if (!self?.entity_id) {
        selfEntity = false
        return
      }
      const entity = await exec(['entity', 'get', self.entity_id])
      selfEntity = entity
      profileForm = {
        name: entity.name ?? '',
        pan: entity.pan ?? '',
        aadhaar: entity.aadhaar ?? '',
        dob: entity.dob ?? '',
      }
    } catch {
      selfEntity = false
    }
  }
  loadProfile()

  async function saveProfile(event) {
    event.preventDefault()
    profileError = ''
    profileSaved = false
    if (!profileForm.name.trim()) {
      profileError = $t('error.required')
      return
    }
    profileSaving = true
    const args = ['entity', 'update', selfEntity.id, '--name', profileForm.name]
    if (profileForm.pan) args.push('--pan', profileForm.pan)
    if (profileForm.aadhaar) args.push('--aadhaar', profileForm.aadhaar)
    if (profileForm.dob) args.push('--dob', profileForm.dob)
    try {
      await exec(args)
      profileSaved = true
    } catch (e) {
      profileError = e.message
    } finally {
      profileSaving = false
    }
  }
```

- [ ] **Step 2: Add the profile section to the template**

Insert this block right after the Appearance `</div>` and before `</section>`:

```svelte
  <div class="settings-section">
    <h3>{$t('settings.profile')}</h3>
    {#if selfEntity === null}
      <p>{$t('common.loading')}</p>
    {:else if selfEntity === false}
      <p class="muted">
        {$t('settings.profile.no_self_entity')}
        <a href="#/setup" onclick={() => navigate('/setup')}>{$t('nav.setup')}</a>
      </p>
    {:else}
      <form onsubmit={saveProfile}>
        <div class="field-row">
          <label>{$t('entity.field.name')}<input bind:value={profileForm.name} required /></label>
          <label>{$t('entity.field.pan')}<input bind:value={profileForm.pan} /></label>
          <label>{$t('entity.field.aadhaar')}<input bind:value={profileForm.aadhaar} /></label>
          <label>{$t('entity.field.dob')}<input type="date" bind:value={profileForm.dob} /></label>
        </div>
        {#if profileError}<p class="error">{profileError}</p>{/if}
        {#if profileSaved}<p class="success">{$t('action.save')} ✓</p>{/if}
        <button type="submit" disabled={profileSaving}>
          {profileSaving ? $t('common.loading') : $t('action.save')}
        </button>
      </form>
    {/if}
  </div>
```

- [ ] **Step 3: Add i18n keys to all three locale files**

In `web/src/locales/en.json`, insert before `"settings.appearance.dark": "Dark"`'s closing (i.e., add after it, before the file's final `}`):

```json
  "settings.appearance.dark": "Dark",
  "settings.profile": "Household profile",
  "settings.profile.no_self_entity": "Set up your household first to edit your profile."
```

In `web/src/locales/gu.json`:

```json
  "settings.appearance.dark": "ડાર્ક",
  "settings.profile": "ઘરની પ્રોફાઇલ",
  "settings.profile.no_self_entity": "તમારી પ્રોફાઇલ સંપાદિત કરવા માટે પહેલા તમારું ઘર સેટ કરો."
```

In `web/src/locales/hi.json`:

```json
  "settings.appearance.dark": "डार्क",
  "settings.profile": "परिवार प्रोफ़ाइल",
  "settings.profile.no_self_entity": "अपनी प्रोफ़ाइल संपादित करने के लिए पहले अपना परिवार सेट अप करें।"
```

- [ ] **Step 4: Verify manually**

With `dokfin serve` and `npm run dev` still running (restart `dokfin serve` if you changed Rust code since):

- On a DB that has run through `/setup` (or the demo seed): open `/settings`, confirm the Household profile section shows the self entity's name/PAN/Aadhaar/DOB prefilled, edit the name, save, confirm the success checkmark appears, then check `/entity` shows the updated name.
- On a fresh DB (`config init --force` with no setup run): confirm the section instead shows the "set up your household first" message with a working link to `/setup`.

- [ ] **Step 5: Commit**

```bash
git add web/src/lib/SettingsPage.svelte web/src/locales/en.json web/src/locales/gu.json web/src/locales/hi.json
git commit -m "feat(web): add household profile section to settings page"
```

---

## Task 4: Fiscal year section

**Files:**
- Modify: `web/src/lib/SettingsPage.svelte`
- Modify: `web/src/locales/en.json`, `web/src/locales/gu.json`, `web/src/locales/hi.json`

**Interfaces:**
- Consumes: `dokfin config show` / `dokfin config set --fiscal-year-start <value>` from Task 1, via `exec(['config', 'show'])` / `exec(['config', 'set', '--fiscal-year-start', value])`.
- Produces: nothing consumed by later tasks (self-contained section).

- [ ] **Step 1: Add fiscal year state and load/save logic**

Add to the `<script>` block in `SettingsPage.svelte` (after the profile logic from Task 3):

```js
  let fiscalYearStart = $state('')
  let fyError = $state('')
  let fySaving = $state(false)
  let fySaved = $state(false)

  async function loadSettings() {
    try {
      const settings = await exec(['config', 'show'])
      fiscalYearStart = settings?.fiscal_year_start ?? ''
    } catch {
      // config show only fails if the DB itself is unreachable; nothing useful to show here
    }
  }
  loadSettings()

  async function saveFiscalYear(event) {
    event.preventDefault()
    fyError = ''
    fySaved = false
    fySaving = true
    try {
      await exec(['config', 'set', '--fiscal-year-start', fiscalYearStart])
      fySaved = true
    } catch (e) {
      fyError = e.message
    } finally {
      fySaving = false
    }
  }
```

- [ ] **Step 2: Add the fiscal year section to the template**

Insert this block right after the Household profile `</div>` and before `</section>`:

```svelte
  <div class="settings-section">
    <h3>{$t('settings.fiscal_year')}</h3>
    <form onsubmit={saveFiscalYear}>
      <div class="field-row">
        <label>
          {$t('settings.fiscal_year.label')}
          <input bind:value={fiscalYearStart} placeholder="MM-DD or YYYY-MM-DD" />
        </label>
      </div>
      {#if fyError}<p class="error">{fyError}</p>{/if}
      {#if fySaved}<p class="success">{$t('action.save')} ✓</p>{/if}
      <button type="submit" disabled={fySaving}>
        {fySaving ? $t('common.loading') : $t('action.save')}
      </button>
    </form>
  </div>
```

- [ ] **Step 3: Add i18n keys to all three locale files**

In `web/src/locales/en.json`:

```json
  "settings.profile.no_self_entity": "Set up your household first to edit your profile.",
  "settings.fiscal_year": "Fiscal year",
  "settings.fiscal_year.label": "Fiscal year start (MM-DD or YYYY-MM-DD)"
```

In `web/src/locales/gu.json`:

```json
  "settings.profile.no_self_entity": "તમારી પ્રોફાઇલ સંપાદિત કરવા માટે પહેલા તમારું ઘર સેટ કરો.",
  "settings.fiscal_year": "નાણાકીય વર્ષ",
  "settings.fiscal_year.label": "નાણાકીય વર્ષની શરૂઆત (MM-DD અથવા YYYY-MM-DD)"
```

In `web/src/locales/hi.json`:

```json
  "settings.profile.no_self_entity": "अपनी प्रोफ़ाइल संपादित करने के लिए पहले अपना परिवार सेट अप करें।",
  "settings.fiscal_year": "वित्तीय वर्ष",
  "settings.fiscal_year.label": "वित्तीय वर्ष की शुरुआत (MM-DD या YYYY-MM-DD)"
```

- [ ] **Step 4: Verify manually**

With `dokfin serve` and `npm run dev` running: open `/settings`, enter a value like `2024-11-01` in the Fiscal year field, save, confirm the success checkmark. Reload the page — confirm the field still shows `2024-11-01` (round-tripped through `config show`). Independently, run `cargo run -- -D <same db path used by serve> config show` and confirm it prints the same value.

- [ ] **Step 5: Commit**

```bash
git add web/src/lib/SettingsPage.svelte web/src/locales/en.json web/src/locales/gu.json web/src/locales/hi.json
git commit -m "feat(web): add fiscal year section to settings page"
```

---

## Task 5: Data & backup section, final QA pass

**Files:**
- Modify: `web/src/lib/SettingsPage.svelte`
- Modify: `web/src/locales/en.json`, `web/src/locales/gu.json`, `web/src/locales/hi.json`

**Interfaces:**
- Consumes: `navigate` from `web/src/lib/router.js`; `ListRow.svelte` (existing); routes `/setup`, `/backup`, `/snapshot` (existing, unmodified, still registered in `App.svelte`'s `pages` map from Task 2).
- Produces: nothing — this is the last section; the page is complete after this task.

- [ ] **Step 1: Add the data & backup section**

Add `ListRow` and the three route icons to the import line in `SettingsPage.svelte`:

```js
  import { Settings, Sun, Moon } from 'lucide-svelte'
```
→
```js
  import { Settings, Sun, Moon, Sparkles, Archive, Camera } from 'lucide-svelte'
  import ListRow from './ListRow.svelte'
```

Insert this block right after the Fiscal year `</div>` and before `</section>`:

```svelte
  <div class="settings-section">
    <h3>{$t('settings.data')}</h3>
    <ListRow icon={Sparkles} title={$t('settings.data.setup')} onclick={() => navigate('/setup')} />
    <ListRow icon={Archive} title={$t('settings.data.backup')} onclick={() => navigate('/backup')} />
    <ListRow icon={Camera} title={$t('settings.data.snapshot')} onclick={() => navigate('/snapshot')} />
  </div>
```

- [ ] **Step 2: Add i18n keys to all three locale files**

In `web/src/locales/en.json`:

```json
  "settings.fiscal_year.label": "Fiscal year start (MM-DD or YYYY-MM-DD)",
  "settings.data": "Data & backup",
  "settings.data.setup": "Reset / reseed demo data",
  "settings.data.backup": "Backups",
  "settings.data.snapshot": "Net worth snapshots"
```

In `web/src/locales/gu.json`:

```json
  "settings.fiscal_year.label": "નાણાકીય વર્ષની શરૂઆત (MM-DD અથવા YYYY-MM-DD)",
  "settings.data": "ડેટા અને બેકઅપ",
  "settings.data.setup": "ડેમો ડેટા રીસેટ / ફરીથી લોડ કરો",
  "settings.data.backup": "બેકઅપ",
  "settings.data.snapshot": "ચોખ્ખી સંપત્તિ સ્નેપશોટ"
```

In `web/src/locales/hi.json`:

```json
  "settings.fiscal_year.label": "वित्तीय वर्ष की शुरुआत (MM-DD या YYYY-MM-DD)",
  "settings.data": "डेटा और बैकअप",
  "settings.data.setup": "डेमो डेटा रीसेट / फिर से लोड करें",
  "settings.data.backup": "बैकअप",
  "settings.data.snapshot": "नेट वर्थ स्नैपशॉट"
```

- [ ] **Step 3: Full manual QA pass**

With `dokfin serve` and `npm run dev` running:

- Open `/settings`. Confirm all five sections render: Language, Appearance, Household profile, Fiscal year, Data & backup.
- Click each of the three Data & backup rows; confirm each navigates to its existing page (`/setup`, `/backup`, `/snapshot`) and that page still works exactly as before (unmodified).
- Switch language to Gujarati (`ગુજરાતી`) via the Settings page itself; confirm all five section headers and the Data & backup row labels update, and no key falls back to showing a raw dot-path like `settings.data.setup`.
- Switch language to Hindi; repeat the same check.
- Toggle Dark mode; confirm it persists across a full page reload and across navigating to `/setup`/`/backup`/`/snapshot` and back.
- Run `python3 -c "import json; a=json.load(open('web/src/locales/en.json')); b=json.load(open('web/src/locales/gu.json')); c=json.load(open('web/src/locales/hi.json')); assert set(a)==set(b)==set(c), (set(a)-set(b), set(a)-set(c))"` and confirm it exits without an `AssertionError` — the three locale files stayed in sync across all four tasks.

- [ ] **Step 4: Run the full Rust test suite one more time**

Run: `cargo test`
Expected: PASS (this task touches no Rust code, but this confirms nothing upstream broke across the whole plan).

- [ ] **Step 5: Commit**

```bash
git add web/src/lib/SettingsPage.svelte web/src/locales/en.json web/src/locales/gu.json web/src/locales/hi.json
git commit -m "feat(web): add data and backup links to settings page"
```
