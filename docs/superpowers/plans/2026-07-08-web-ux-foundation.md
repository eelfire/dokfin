# Web UX Redesign — Foundation (Design Tokens + Home Dashboard) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [x]`) syntax for tracking.

**Goal:** Build the design-token system and three shared presentational components (`ListRow`, `HeroStat`, `QuickActionGrid`) validated in `docs/superpowers/specs/2026-07-08-web-ux-redesign-design.md`, and use them to rebuild the Home dashboard — replacing hand-rolled markup with the new pattern, with a real Recent Activity feed. This is the foundation the next plan (guided add-flows + nav restructure) builds on.

**Architecture:** Pure `web/` frontend work except one small, isolated Rust bug fix (Task 1) discovered while designing the activity feed. No new dependencies, no changes to `/api/exec`'s contract — every new UI calls the same CLI commands the app already calls via `exec()`.

**Tech Stack:** Svelte 5 (runes: `$props`, `$state`, `$derived`), existing `lucide-svelte` icon set, existing Pico CSS base + new CSS custom properties layered on top.

## Global Constraints

- Never touch `~/.dokfin/dokfin.db` directly — Rust changes are verified via `tempdir()` + `-D <path>` per `tests/integration/mod.rs`'s existing helpers.
- Frontend changes are verified in a real browser (build + `dokfin serve` + Playwright), per this project's established practice — there is no JS test framework in `web/package.json` and this plan does not add one.
- Every new Svelte component takes plain data via props — no component reaches into `$locale` or other global stores itself unless it's a top-level page (`Home.svelte`). This keeps `ListRow`/`HeroStat`/`QuickActionGrid` reusable by the next plan's guided flows without dragging in formatting/locale concerns.
- Follow the design tokens in the spec exactly (colors, radii, spacing) — don't invent new ad hoc values.

---

### Task 1: Fix `EntrySummary.total_amount` to reflect the real transaction amount

**Problem found while designing the activity feed:** `models::entry::list_by_book`'s SQL is `COALESCE(SUM(el.amount), 0.0) as total_amount`, summing every `entry_lines` row for an entry — both its debit line(s) *and* credit line(s). Since `amount` is always stored positive (sign comes from the separate `side` column, confirmed in `src/core/journal.rs`), a simple balanced 2-line entry (₹1,240 debit + ₹1,240 credit) reports `total_amount: 2480.0` — double the real amount. Home's Recent Activity feed (Task 6) would show wrong numbers if built on top of this as-is.

**Files:**
- Modify: `src/models/entry.rs:23-75` (`list_by_book`)
- Test: `tests/integration/mod.rs`

**Interfaces:**
- Produces: `EntrySummary.total_amount` now equals the entry's debit total (== credit total in any balanced entry), not `2×` that.

- [x] **Step 1: Write the failing test**

Add to `tests/integration/mod.rs` (anywhere after the existing `dokfin()`/`init_test_db()` helpers, e.g. near other `ledger entry` tests — search the file for `"entry"` to place it next to related coverage):

```rust
#[test]
fn test_entry_list_total_amount_is_not_doubled() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    dokfin(&dir)
        .args(["entity", "create", "--id", "entity-a", "--name", "A", "--type", "individual"])
        .assert().success();
    dokfin(&dir)
        .args(["ledger", "book", "create", "--id", "book-a", "--name", "Book A", "--entity-id", "entity-a"])
        .assert().success();
    dokfin(&dir)
        .args(["ledger", "account", "create", "--id", "acct-expense", "--book", "book-a", "--name", "Expense", "--type", "expense"])
        .assert().success();
    dokfin(&dir)
        .args(["ledger", "account", "create", "--id", "acct-bank", "--book", "book-a", "--name", "Bank", "--type", "asset"])
        .assert().success();

    dokfin(&dir)
        .args([
            "ledger", "entry", "create",
            "--book", "book-a",
            "--date", "2026-01-01",
            "--narration", "Grocery",
            "--lines", "acct-expense:d:1240,acct-bank:c:1240",
        ])
        .assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "entry", "list", "--book", "book-a", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());
    let entries: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(entries[0]["total_amount"], 1240.0);
}
```

- [x] **Step 2: Run test to verify it fails**

Run: `cargo test test_entry_list_total_amount_is_not_doubled -- --nocapture`
Expected: FAIL — `assertion failed: entries[0]["total_amount"] == 1240.0`, actual `2480.0`.

- [x] **Step 3: Fix the SQL**

In `src/models/entry.rs`, change the `SELECT` in `list_by_book`:

```rust
    let mut sql = String::from(
        "SELECT e.id, e.book_id, e.date, e.narration, \
         COUNT(el.id) as line_count, \
         COALESCE(SUM(el.amount), 0.0) as total_amount \
         FROM entries e LEFT JOIN entry_lines el ON el.entry_id = e.id \
         WHERE e.book_id = ?1",
    );
```

to:

```rust
    let mut sql = String::from(
        "SELECT e.id, e.book_id, e.date, e.narration, \
         COUNT(el.id) as line_count, \
         COALESCE(SUM(CASE WHEN el.side = 'debit' THEN el.amount ELSE 0 END), 0.0) as total_amount \
         FROM entries e LEFT JOIN entry_lines el ON el.entry_id = e.id \
         WHERE e.book_id = ?1",
    );
```

- [x] **Step 4: Run test to verify it passes**

Run: `cargo test test_entry_list_total_amount_is_not_doubled -- --nocapture`
Expected: PASS

- [x] **Step 5: Run the full suite to confirm no regressions**

Run: `cargo test`
Expected: all tests pass (66 total: 65 existing + 1 new).

- [x] **Step 6: Commit**

```bash
git add src/models/entry.rs tests/integration/mod.rs
git commit -m "fix(ledger): entry list total_amount summed both debit and credit lines

COALESCE(SUM(el.amount)) counted every entry_lines row, so a balanced
2-line entry reported double its real amount (amount is stored
unsigned, side carries direction). Sum only the debit side, which
equals the credit side in any balanced entry — the actual transaction
amount. Found while building the Home activity feed, which needs this
number to be correct."
```

---

### Task 2: Design tokens

**Files:**
- Create: `web/src/design-tokens.css`
- Modify: `web/index.html:1-14` (import the new stylesheet)

**Interfaces:**
- Produces: CSS custom properties (`--neutral-900`, `--positive`, `--radius-md`, etc.) available globally to every component from Task 3 onward.

- [x] **Step 1: Create the token file**

```css
/* web/src/design-tokens.css */
:root {
  /* Neutrals */
  --neutral-900: #18181B;
  --neutral-500: #71717A;
  --neutral-300: #A1A1AA;
  --neutral-200: #E4E4E7;
  --neutral-50: #FAFAFA;

  /* Semantic */
  --positive: #16A34A;
  --negative: #DC2626;

  /* Category accents: [background tint, icon/text color] */
  --accent-expense-bg: #DBEAFE;   --accent-expense: #2563EB;
  --accent-split-bg: #F3E8FF;     --accent-split: #7C3AED;
  --accent-contribute-bg: #FEF3C7; --accent-contribute: #D97706;
  --accent-budget-bg: #CCFBF1;    --accent-budget: #0D9488;
  --accent-ledger-bg: #F1F5F9;    --accent-ledger: #475569;
  --accent-invest-bg: #E0E7FF;    --accent-invest: #4F46E5;
  --accent-loan-bg: #FFE4E6;      --accent-loan: #E11D48;
  --accent-insurance-bg: #CFFAFE; --accent-insurance: #0891B2;

  /* Radius */
  --radius-sm: 6px;
  --radius-md: 9px;
  --radius-lg: 14px;

  /* Spacing (4px base) */
  --space-1: 4px;
  --space-2: 8px;
  --space-3: 12px;
  --space-4: 16px;
  --space-6: 24px;
  --space-8: 32px;
}
```

- [x] **Step 2: Import it**

In `web/index.html`, add the stylesheet link right after the existing Pico CSS link:

```html
    <link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/@picocss/pico@2/css/pico.min.css" />
    <link rel="stylesheet" href="/src/design-tokens.css" />
```

- [x] **Step 3: Verify no regression**

Run: `cd web && bun run build`
Expected: builds clean, no errors (this file only adds CSS variables, nothing consumes them yet, so no visual change is expected at this step).

- [x] **Step 4: Commit**

```bash
git add web/src/design-tokens.css web/index.html
git commit -m "feat(web): add design token stylesheet (colors, radius, spacing)"
```

---

### Task 3: `ListRow.svelte`

Replaces `DomainPage`'s raw `<table>` output pattern, and is what Home's activity feed (Task 6) is built from. Pure presentational component — all data comes in as props, no store access.

**Files:**
- Create: `web/src/lib/ListRow.svelte`

**Interfaces:**
- Consumes: nothing external.
- Produces: `<ListRow icon={IconComponent} iconBg="var(--accent-expense-bg)" iconColor="var(--accent-expense)" title="Grocery" subtitle="Today · Household" value="−₹1,240" valueColor="var(--negative)" />` — every prop except `icon`/`title` is optional.

- [x] **Step 1: Write the component**

```svelte
<!-- web/src/lib/ListRow.svelte -->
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
  } = $props()
</script>

<div class="list-row">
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
</div>

<style>
  .list-row {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-3);
    border: 1px solid var(--neutral-200);
    border-radius: var(--radius-md);
    margin-bottom: var(--space-2);
  }
  .list-row-icon {
    width: 34px;
    height: 34px;
    border-radius: var(--radius-sm);
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }
  .list-row-text {
    flex: 1;
    min-width: 0;
  }
  .list-row-title {
    font-size: 0.85rem;
    font-weight: 600;
    color: var(--neutral-900);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .list-row-subtitle {
    font-size: 0.72rem;
    color: var(--neutral-300);
  }
  .list-row-value {
    font-size: 0.85rem;
    font-weight: 700;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
  .list-row-badge {
    font-size: 0.68rem;
    font-weight: 700;
    padding: 0.15rem 0.55rem;
    border-radius: 999px;
    white-space: nowrap;
  }
</style>
```

- [x] **Step 2: Commit**

```bash
git add web/src/lib/ListRow.svelte
git commit -m "feat(web): add ListRow component (table replacement)"
```

---

### Task 4: `HeroStat.svelte`

**Files:**
- Create: `web/src/lib/HeroStat.svelte`

**Interfaces:**
- Consumes: nothing external.
- Produces: `<HeroStat label="Family Net Worth" value="₹1,42,80,000" subs={[{label: 'Assets', value: '₹1.6Cr', tone: 'positive'}, {label: 'Liabilities', value: '₹17L', tone: 'negative'}]} />`

- [x] **Step 1: Write the component**

```svelte
<!-- web/src/lib/HeroStat.svelte -->
<script>
  let { label, value, subs = [] } = $props()
</script>

<article class="hero-stat">
  <div class="hero-stat-label">{label}</div>
  <div class="hero-stat-value">{value}</div>
  {#if subs.length}
    <div class="hero-stat-subs">
      {#each subs as s (s.label)}
        <span>
          {s.label}
          <b class={s.tone === 'positive' ? 'tone-positive' : s.tone === 'negative' ? 'tone-negative' : ''}>{s.value}</b>
        </span>
      {/each}
    </div>
  {/if}
</article>

<style>
  .hero-stat {
    background: var(--neutral-900);
    border-radius: var(--radius-lg);
    padding: var(--space-4) var(--space-6);
    margin-bottom: var(--space-4);
  }
  .hero-stat-label {
    font-size: 0.72rem;
    color: var(--neutral-300);
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }
  .hero-stat-value {
    font-size: 1.9rem;
    font-weight: 700;
    color: #fff;
    font-variant-numeric: tabular-nums;
    margin-top: var(--space-1);
  }
  .hero-stat-subs {
    display: flex;
    gap: var(--space-4);
    margin-top: var(--space-3);
  }
  .hero-stat-subs span {
    font-size: 0.72rem;
    color: #D4D4D8;
  }
  .hero-stat-subs b {
    font-weight: 700;
    margin-left: 0.3em;
  }
  .tone-positive { color: #4ADE80; }
  .tone-negative { color: #F87171; }
</style>
```

- [x] **Step 2: Commit**

```bash
git add web/src/lib/HeroStat.svelte
git commit -m "feat(web): add HeroStat component"
```

---

### Task 5: `QuickActionGrid.svelte`

For this plan, actions navigate to the existing raw pages (`/journal-entry`, `/expense`, `/budget-contribute`, `/budget`) — real, working destinations today. The next plan swaps these same 4 destinations for guided bottom sheets without changing this component's API.

**Files:**
- Create: `web/src/lib/QuickActionGrid.svelte`

**Interfaces:**
- Consumes: `navigate` from `web/src/lib/router.js` (existing, used identically in `SetupPage.svelte`).
- Produces: `<QuickActionGrid actions={[{icon, iconBg, iconColor, labelKey, href}]} />`

- [x] **Step 1: Write the component**

```svelte
<!-- web/src/lib/QuickActionGrid.svelte -->
<script>
  import { t } from './i18n'
  import { navigate } from './router.js'

  let { actions } = $props()
</script>

<div class="quick-action-grid">
  {#each actions as a (a.href)}
    {@const Icon = a.icon}
    <button type="button" class="quick-action" onclick={() => navigate(a.href)}>
      <span class="quick-action-icon" style="background:{a.iconBg}">
        <Icon size={22} strokeWidth={2} color={a.iconColor} aria-hidden="true" />
      </span>
      <span class="quick-action-label">{$t(a.labelKey)}</span>
    </button>
  {/each}
</div>

<style>
  .quick-action-grid {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: var(--space-3);
    margin-bottom: var(--space-4);
  }
  @media (max-width: 480px) {
    .quick-action-grid { grid-template-columns: repeat(2, 1fr); }
  }
  .quick-action {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-1);
    background: none;
    border: none;
    padding: var(--space-2);
    cursor: pointer;
    font: inherit;
  }
  .quick-action-icon {
    width: 46px;
    height: 46px;
    border-radius: 50%;
    display: flex;
    align-items: center;
    justify-content: center;
  }
  .quick-action-label {
    font-size: 0.68rem;
    font-weight: 600;
    color: var(--neutral-900);
    text-align: center;
    line-height: 1.15;
  }
</style>
```

- [x] **Step 2: Commit**

```bash
git add web/src/lib/QuickActionGrid.svelte
git commit -m "feat(web): add QuickActionGrid component"
```

---

### Task 6: Rebuild Home with the new components + a real activity feed

**Files:**
- Modify: `web/src/lib/Home.svelte` (full rewrite)
- Create: `web/src/lib/format.js` (extract `money()` so `HeroStat`/`ListRow` callers share one formatter — those components themselves stay locale-agnostic per the Global Constraints)
- Modify: `web/src/locales/en.json`, `web/src/locales/gu.json`, `web/src/locales/hi.json` (5 new keys each)

**Interfaces:**
- Consumes: `ListRow`, `HeroStat`, `QuickActionGrid` (Tasks 3-5); `exec` from `api.js`; `loadBooks` — **new** addition to `references.js` is not needed, `exec(['ledger', 'book', 'list'])` is called directly since Home needs the raw list to pick the first book, not the cached label-mapped shape `references.js` returns for pickers.
- Produces: nothing new consumed elsewhere in this plan.

- [x] **Step 1: Extract the money formatter**

```js
// web/src/lib/format.js
const intlLocale = { en: 'en-IN', gu: 'gu-IN', hi: 'hi-IN' }

export function money(n, localeCode) {
  return new Intl.NumberFormat(intlLocale[localeCode] ?? 'en-IN', {
    style: 'currency',
    currency: 'INR',
    maximumFractionDigits: 0,
  }).format(n ?? 0)
}
```

- [x] **Step 2: Add the new locale keys**

In `web/src/locales/en.json`, add after the existing `"home.snapshot_history"` line:

```json
  "home.recent_activity": "Recent Activity",
  "home.quick_add_expense": "Add Expense",
  "home.quick_split": "Split a Bill",
  "home.quick_contribute": "Contribute",
  "home.quick_budget": "View Budget",
```

In `web/src/locales/gu.json`, same position:

```json
  "home.recent_activity": "તાજેતરની પ્રવૃત્તિ",
  "home.quick_add_expense": "ખર્ચ ઉમેરો",
  "home.quick_split": "બિલ વહેંચો",
  "home.quick_contribute": "યોગદાન આપો",
  "home.quick_budget": "બજેટ જુઓ",
```

In `web/src/locales/hi.json`, same position:

```json
  "home.recent_activity": "हाल की गतिविधि",
  "home.quick_add_expense": "खर्च जोड़ें",
  "home.quick_split": "बिल बांटें",
  "home.quick_contribute": "योगदान करें",
  "home.quick_budget": "बजट देखें",
```

- [x] **Step 3: Rewrite Home.svelte**

```svelte
<!-- web/src/lib/Home.svelte -->
<script>
  import { t, locale } from './i18n'
  import { exec } from './api'
  import { money } from './format.js'
  import HeroStat from './HeroStat.svelte'
  import QuickActionGrid from './QuickActionGrid.svelte'
  import ListRow from './ListRow.svelte'
  import { ShoppingCart, Receipt, HandCoins, Wallet } from 'lucide-svelte'

  let report = $state(null)
  let allocation = $state({})
  let snapshots = $state([])
  let activity = $state([])
  let error = $state('')

  const actions = [
    { icon: ShoppingCart, iconBg: 'var(--accent-expense-bg)', iconColor: 'var(--accent-expense)', labelKey: 'home.quick_add_expense', href: '/journal-entry' },
    { icon: Receipt, iconBg: 'var(--accent-split-bg)', iconColor: 'var(--accent-split)', labelKey: 'home.quick_split', href: '/expense' },
    { icon: HandCoins, iconBg: 'var(--accent-contribute-bg)', iconColor: 'var(--accent-contribute)', labelKey: 'home.quick_contribute', href: '/budget-contribute' },
    { icon: Wallet, iconBg: 'var(--accent-budget-bg)', iconColor: 'var(--accent-budget)', labelKey: 'home.quick_budget', href: '/budget' },
  ]

  async function load() {
    try {
      const [nw, alloc, history, books] = await Promise.all([
        exec(['report', 'networth']),
        exec(['report', 'allocation']),
        exec(['snapshot', 'history', '--limit', '5']),
        exec(['ledger', 'book', 'list']),
      ])
      report = nw
      allocation = alloc?.allocation ?? {}
      snapshots = Array.isArray(history) ? history : []

      // ponytail: activity feed uses the family's first book — correct for the
      // common single-family setup; a book switcher is out of scope here.
      const firstBook = Array.isArray(books) && books.length ? books[0] : null
      if (firstBook) {
        const entries = await exec(['ledger', 'entry', 'list', '--book', firstBook.id])
        activity = Array.isArray(entries) ? entries.slice(0, 8) : []
      }
    } catch (e) {
      error = e.message
    }
  }

  load()
</script>

<section>
  <h2 class="page-header">{$t('home.title')}</h2>

  {#if error}
    <p class="error">{error}</p>
    <p><a href="#/setup">{$t('setup.title')}</a></p>
  {:else if report}
    <HeroStat
      label={$t('home.net_worth')}
      value={money(report.net_worth, $locale)}
      subs={[
        { label: $t('home.total_assets'), value: money(report.total_assets, $locale), tone: 'positive' },
        { label: $t('home.total_liabilities'), value: money(report.total_liabilities, $locale), tone: 'negative' },
      ]}
    />

    <QuickActionGrid {actions} />

    {#if report.net_worth === 0}
      <p><a href="#/setup">{$t('setup.title')}</a></p>
    {/if}

    <h3>{$t('home.recent_activity')}</h3>
    {#if activity.length}
      {#each activity as e (e.id)}
        <ListRow
          icon={ShoppingCart}
          iconBg="var(--accent-expense-bg)"
          iconColor="var(--accent-expense)"
          title={e.narration}
          subtitle={e.date}
          value={money(e.total_amount, $locale)}
        />
      {/each}
    {:else}
      <p class="muted">{$t('common.empty')}</p>
    {/if}

    {#if Object.keys(allocation).length}
      <h3>{$t('home.allocation')}</h3>
      {#each Object.entries(allocation) as [key, val] (key)}
        <ListRow
          icon={Wallet}
          iconBg="var(--accent-invest-bg)"
          iconColor="var(--accent-invest)"
          title={key.replace(/_/g, ' ')}
          value="{money(val.value, $locale)} ({val.percent}%)"
        />
      {/each}
    {/if}

    {#if snapshots.length}
      <h3>{$t('home.snapshot_history')}</h3>
      {#each snapshots as s (s.id ?? s.taken_at)}
        <ListRow
          icon={Wallet}
          iconBg="var(--neutral-50)"
          iconColor="var(--neutral-500)"
          title={money(s.net_worth, $locale)}
          subtitle={s.date ?? s.taken_at}
          value={s.growth_pct != null ? `${s.growth_pct}%` : ''}
          valueColor={s.growth_pct >= 0 ? 'var(--positive)' : 'var(--negative)'}
        />
      {/each}
    {/if}
  {:else}
    <p>{$t('common.loading')}</p>
  {/if}
</section>
```

Note: the allocation/activity rows all reuse `ShoppingCart`/`Wallet` icons rather than per-category icons — real per-category icon mapping (e.g. reading which ledger account a line hit) is Tier 2/3 rollout work, not this plan; the point of this task is the new visual pattern and a working, correct activity feed, not exhaustive icon coverage.

- [x] **Step 4: Build and fix any errors**

Run: `cd web && bun run build`
Expected: builds clean. If `ShoppingCart` fails to resolve from `lucide-svelte`, re-check `web/node_modules/lucide-svelte/dist/icons/shopping-cart.svelte` exists (verified present during planning) — a stale `node_modules` would be the only reason this fails.

- [x] **Step 5: Commit**

```bash
git add web/src/lib/Home.svelte web/src/lib/format.js web/src/locales/en.json web/src/locales/gu.json web/src/locales/hi.json
git commit -m "feat(web): rebuild Home with HeroStat/QuickActionGrid/ListRow

Replaces hand-rolled hero markup and raw <ul> lists with the new
shared components. Adds a real Recent Activity feed sourced from the
family's ledger entries (first book from 'ledger book list' — a book
switcher is out of scope here)."
```

---

### Task 7: Full browser verification

**Goal:** Confirm the rebuilt Home renders correctly with real seeded data, with an empty/fresh database, and that nothing else in the app regressed — following this project's established verification practice (no automated frontend tests exist; browser-driven checks are how `web/` changes get verified, per `CLAUDE.md` and this session's prior smoke-test work).

- [x] **Step 1: Build and launch against seeded demo data**

```bash
cd /home/eelfire/ouch/dokfin
make web-build
cargo build
cargo run -- -D /tmp/dokfin-foundation-check.db config seed-demo --force
cargo run -- -D /tmp/dokfin-foundation-check.db serve --static-dir web/dist --port 5098
```

- [x] **Step 2: Screenshot Home with real data**

Use the `run` skill (or a Playwright script per `examples/playwright.md`) to navigate to `http://localhost:5098/#/`, wait for network idle, and screenshot. Verify visually:
- Dark hero card shows a non-zero net worth with green assets / red liabilities figures.
- Quick-action grid shows 4 icons (cart/receipt/hand-coins/wallet), each tapping through to its existing page.
- Recent Activity shows real rows with correct (not doubled) amounts — cross-check one row's amount against `curl -s -X POST http://localhost:5098/api/exec -H 'content-type: application/json' -d '{"args":["ledger","entry","list","--book","<first-book-id-from-seed>"]}'` to confirm `total_amount` matches what Task 1 fixed.
- No console errors (`page.on('pageerror')` / `page.on('console')` per this session's earlier smoke-test pattern).

- [x] **Step 3: Verify the empty-database state**

```bash
cargo run -- -D /tmp/dokfin-foundation-check-empty.db config init --force
cargo run -- -D /tmp/dokfin-foundation-check-empty.db serve --static-dir web/dist --port 5097
```

Navigate to `http://localhost:5097/#/`. Expected: `report networth` on a freshly-initialized (no entities/books) database — confirm what the current behavior actually is (either an error state pointing to Setup, matching the existing `{#if error}` branch, or a `net_worth: 0` state) and verify Home doesn't crash either way. This is existing behavior from before this plan touched anything, not something Task 6 needs to fix; the check here is only "no crash, no blank page."

- [x] **Step 4: Regression-check a couple of untouched pages**

Navigate to `#/chit` and `#/budget` — confirm they still render exactly as before (this plan didn't touch `DomainPage.svelte`, so this is a quick sanity check, not an expected source of bugs).

- [x] **Step 5: Stop the servers**

Kill both `cargo run -- serve` processes started in Steps 1 and 3.

- [x] **Step 6: Run the Rust suite once more for a clean final state**

Run: `cargo test`
Expected: all tests pass.

---

## Self-Review

- **Spec coverage:** This plan covers the spec's design tokens, `HeroStat`, `QuickActionGrid`, `ListRow`, and the Home rebuild. It does **not** cover `BottomSheet`, `AmountInput`, `ChipPicker`, the three guided add-flow sheets, the Setup default-accounts extension, the Budget status page, or the nav/shell restructure — those are the next plan, since they depend on components this plan hasn't built yet and a Home dashboard alone is already a complete, shippable improvement.
- **Placeholder scan:** No TBDs. Every component has complete code; the one open call (Step 3 of Task 7, empty-DB behavior) is explicitly scoped as "observe and confirm no crash," not a vague "handle appropriately."
- **Type/interface consistency:** `ListRow`/`HeroStat`/`QuickActionGrid` prop names used in Task 6's `Home.svelte` match exactly what Tasks 3-5 define. `money()`'s signature (`money(n, localeCode)`) matches every call site in Task 6.
