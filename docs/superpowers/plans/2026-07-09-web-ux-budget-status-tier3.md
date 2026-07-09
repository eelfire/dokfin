# Budget Status Page + Tier 3 Light-Touch Pass Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [x]`) syntax for tracking.

**Goal:** Ship the last two pieces of `docs/superpowers/specs/2026-07-08-web-ux-redesign-design.md`: (1) a dedicated Budget Status page (Tier 1 item 4 — "Check Budget / Home status"), and (2) the Tier 3 light-touch design-token pass on calculators, import pages, and the one remaining bespoke admin page (Setup).

**Architecture:** The Budget Status page is a new bespoke Svelte component (like `Home.svelte`, not `DomainPage`-driven) reusing `HeroStat`/`ChipPicker`/`ListRow` from Tier 1, backed entirely by two existing CLI commands (`budget list`, `budget track <id>`) — no backend changes. Tier 3 pages (`CalculatorPage.svelte`, `ImportPage.svelte`, `SetupPage.svelte`) already ride on shared global classes in `app.css` (`.error`, `.success`, `.balance-line`, `.result`, `.muted`, `header`, `aside`, `main`, `.field-row`, `.secondary-form`) — swapping the raw hex/`--pico-*` values in those shared rules for this project's own tokens (`--negative`, `--positive`, `--neutral-300`, `--radius-md`, `--space-*`) upgrades every Tier 3 page in one CSS edit, the same centralizing trick Tier 2 used via `DomainPage.svelte`. Along the way, `AccountSelect.svelte` (used only by `JournalEntryPage.svelte`) gets the same `<select>` → `ChipPicker` swap `EntitySelect`/`BookSelect` already got in Tier 2, closing out the last raw-select reference picker in the app.

**Tech Stack:** Svelte 5 (runes), `ChipPicker`/`ListRow`/`HeroStat` from Tier 1, Vite build, `dokfin serve --static-dir web/dist` (no server restart needed between iterations — `bun run build` + browser refresh).

## Global Constraints

- No backend/CLI changes — `budget list` and `budget track <budget_id>` already exist and return everything needed (verified against `src/models/budget.rs`).
- Do not touch table-related CSS (`table`, `td`, `th.muted-col`, `td.muted-col`, `td.primary-col`, `td.num`, `.table-wrap`) — still used by `DetailPage.svelte`, out of scope for both pieces of this plan.
- Token swaps in `app.css` only happen where the existing raw value has an **exact** match in `web/src/design-tokens.css`'s scale (e.g. `0.75rem` gap = `--space-3` because `--space-3: 12px`). `.page-header`'s `gap: 0.6rem` has no exact match — leave it untouched rather than nudging the visual proportions.
- Every task ends with `bun run build` (from `web/`) and a Playwright check against the scratch server at `http://localhost:5087` (already built as a release binary this session; if it's not running, start it with `cargo run --release -- serve --static-dir web/dist -D <tempdir>/verify.db --port 5087`, never `~/.dokfin/dokfin.db`).
- Any new locale key gets real translations in all three of `web/src/locales/en.json`, `gu.json`, `hi.json` — they are line-for-line parallel (233 lines each), never English-only.
- Reuse `/home/eelfire/.claude/jobs/e9b3ddfb/tmp/pwdriver/` for verification scripts.

---

## Task 1: Budget Status page

**Files:**
- Create: `web/src/lib/BudgetStatusPage.svelte`
- Modify: `web/src/App.svelte` (import, pages map, planning group, render branch)
- Modify: `web/src/locales/en.json`, `web/src/locales/gu.json`, `web/src/locales/hi.json`

**Interfaces:**
- Consumes: `exec(['budget', 'list'])` → `[{id, name, period_type, total_limit, actual_total, variance}]`; `exec(['budget', 'track', budgetId])` → `[{category_id, name, limit, actual, variance}]`; `HeroStat.svelte`'s `{label, value, subs: [{label, value, tone}]}`; `ChipPicker.svelte`'s `{options, value=$bindable('')}`; `ListRow.svelte`'s `{icon, iconBg, iconColor, title, subtitle, value, valueColor}`; `money(n, locale)` from `./format.js`.
- Produces: route `/budget-status`, nav key `nav.budget_status`, importable as `BudgetStatusPage` — consumed by Task 2 (Home/bottom-tab repointing).

- [x] **Step 1: Add locale keys**

In `web/src/locales/en.json`, insert this line right after `"nav.budget_contribute": "Budget Contributions",` (currently line 9):
```json
  "nav.budget_status": "Budget Status",
```

Then insert these lines right after `"budget.field.entity_id": "Entity ID",` (currently line 64):
```json
  "budget_status.title": "Budget status",
  "budget_status.field.budget": "Budget",
  "budget_status.total_budget": "Total budget",
  "budget_status.remaining": "Remaining",
  "budget_status.create_first": "Create a budget to get started",
```

In `web/src/locales/gu.json`, insert at the same two positions (right after `"nav.budget_contribute"` and right after `"budget.field.entity_id"`):
```json
  "nav.budget_status": "બજેટ સ્થિતિ",
```
```json
  "budget_status.title": "બજેટ સ્થિતિ",
  "budget_status.field.budget": "બજેટ",
  "budget_status.total_budget": "કુલ બજેટ",
  "budget_status.remaining": "બાકી",
  "budget_status.create_first": "શરૂ કરવા માટે બજેટ બનાવો",
```

In `web/src/locales/hi.json`, insert at the same two positions:
```json
  "nav.budget_status": "बजट स्थिति",
```
```json
  "budget_status.title": "बजट स्थिति",
  "budget_status.field.budget": "बजट",
  "budget_status.total_budget": "कुल बजट",
  "budget_status.remaining": "शेष",
  "budget_status.create_first": "शुरू करने के लिए बजट बनाएं",
```

- [x] **Step 2: Create BudgetStatusPage.svelte**

```svelte
<script>
  import { t, locale } from './i18n'
  import { exec } from './api'
  import { money } from './format.js'
  import PageHeader from './PageHeader.svelte'
  import HeroStat from './HeroStat.svelte'
  import ChipPicker from './ChipPicker.svelte'
  import ListRow from './ListRow.svelte'
  import { PieChart, Tag } from 'lucide-svelte'

  let budgets = $state([])
  let selectedBudget = $state('')
  let categories = $state([])
  let error = $state('')
  let loading = $state(false)

  async function loadBudgets() {
    budgets = await exec(['budget', 'list']).catch(() => [])
    if (budgets.length && !selectedBudget) selectedBudget = budgets[0].id
  }

  async function loadTrack() {
    if (!selectedBudget) {
      categories = []
      return
    }
    loading = true
    error = ''
    try {
      categories = await exec(['budget', 'track', selectedBudget])
    } catch (e) {
      error = e.message
    } finally {
      loading = false
    }
  }

  let currentBudget = $derived(budgets.find((b) => b.id === selectedBudget))

  $effect(() => {
    void selectedBudget
    loadTrack()
  })

  loadBudgets()
</script>

<section>
  <PageHeader icon={PieChart} titleKey="budget_status.title" />

  {#if budgets.length === 0}
    <p class="muted">{$t('common.empty')}</p>
    <p><a href="#/budget">{$t('budget_status.create_first')}</a></p>
  {:else}
    <div class="field-label">{$t('budget_status.field.budget')}</div>
    <ChipPicker
      bind:value={selectedBudget}
      options={budgets.map((b) => ({ id: b.id, label: b.name, initials: b.name?.[0] ?? '?', iconBg: 'var(--accent-budget-bg)', iconColor: 'var(--accent-budget)' }))}
    />

    {#if currentBudget}
      <HeroStat
        label={currentBudget.name}
        value={money(currentBudget.actual_total, $locale)}
        subs={[
          { label: $t('budget_status.total_budget'), value: money(currentBudget.total_limit, $locale) },
          { label: $t('budget_status.remaining'), value: money(currentBudget.variance, $locale), tone: currentBudget.variance >= 0 ? 'positive' : 'negative' },
        ]}
      />
    {/if}

    {#if error}<p class="error">{error}</p>{/if}
    {#if loading}<p>{$t('common.loading')}</p>{/if}

    {#if categories.length}
      {#each categories as c (c.category_id)}
        <ListRow
          icon={Tag}
          iconBg="var(--accent-budget-bg)"
          iconColor="var(--accent-budget)"
          title={c.name}
          subtitle={`${money(c.actual, $locale)} / ${money(c.limit, $locale)}`}
          value={money(c.variance, $locale)}
          valueColor={c.variance >= 0 ? 'var(--positive)' : 'var(--negative)'}
        />
      {/each}
    {:else if !loading}
      <p class="muted">{$t('common.empty')}</p>
    {/if}
  {/if}
</section>
```

- [x] **Step 3: Wire the route into App.svelte**

In `web/src/App.svelte`, add the import right after the `ContributeSheet` import:
```js
  import ContributeSheet from './lib/ContributeSheet.svelte'
  import BudgetStatusPage from './lib/BudgetStatusPage.svelte'
```

Add `PieChart` to the existing lucide-svelte import line:
```js
  import { Home as HomeIcon, FilePlus2, Sparkles, LayoutGrid, Wallet, ShoppingCart, Receipt, HandCoins, PieChart } from 'lucide-svelte'
```

In the `pages` object, replace:
```js
    '/budget': { config: budgetConfig, navKey: 'nav.budget' },
    '/budget-contribute': { config: budgetContributeConfig, navKey: 'nav.budget_contribute' },
```
with:
```js
    '/budget': { config: budgetConfig, navKey: 'nav.budget' },
    '/budget-status': { budgetStatus: true, navKey: 'nav.budget_status', icon: PieChart },
    '/budget-contribute': { config: budgetContributeConfig, navKey: 'nav.budget_contribute' },
```

In the `groups` array, replace:
```js
    { labelKey: 'group.planning', paths: ['/goal', '/budget', '/budget-contribute', '/retirement'] },
```
with:
```js
    { labelKey: 'group.planning', paths: ['/goal', '/budget', '/budget-status', '/budget-contribute', '/retirement'] },
```

In the `<main>` render block, replace:
```svelte
      {:else if current.more}
        <NavList {groups} {pages} currentRoute={$route} {iconFor} />
```
with:
```svelte
      {:else if current.more}
        <NavList {groups} {pages} currentRoute={$route} {iconFor} />
      {:else if current.budgetStatus}
        <BudgetStatusPage />
```

- [x] **Step 4: Build**

Run: `cd web && bun run build`
Expected: build succeeds, no errors.

- [x] **Step 5: Verify with Playwright**

Seed a budget with a category and an actual via curl (the scratch server must already be running at `http://localhost:5087`):
```bash
curl -s -X POST http://localhost:5087/api/exec -H "Content-Type: application/json" -d '{"args":["budget","create","--id","bud-verify","--name","Verify Budget","--period-type","monthly","--total","10000","--start-date","2026-07-01"]}'
curl -s -X POST http://localhost:5087/api/exec -H "Content-Type: application/json" -d '{"args":["budget","category","add","--id","bcat-verify","--budget-id","bud-verify","--name","Groceries","--limit","5000"]}'
```

Write `/home/eelfire/.claude/jobs/e9b3ddfb/tmp/pwdriver/budget-status-check.mjs`:
```js
import { chromium } from 'playwright';

const BASE = 'http://localhost:5087';
const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1280, height: 900 } });

await page.goto(`${BASE}/#/budget-status`, { waitUntil: 'networkidle' });
await page.waitForTimeout(400);

const chipCount = await page.locator('.chip').count();
const heroValue = await page.locator('.hero-stat-value').first().textContent().catch(() => null);
const listRowCount = await page.locator('.list-row').count();
const rowTitle = await page.locator('.list-row-title').first().textContent().catch(() => null);

console.log(JSON.stringify({ chipCount, heroValue, listRowCount, rowTitle }));

await browser.close();
```

Run: `node /home/eelfire/.claude/jobs/e9b3ddfb/tmp/pwdriver/budget-status-check.mjs`
Expected: `chipCount >= 1` (the budget picker), `heroValue` is a money string (e.g. `"₹0"` since no actuals were recorded), `listRowCount === 1`, `rowTitle === "Groceries"`.

- [x] **Step 6: Commit**

```bash
git add web/src/lib/BudgetStatusPage.svelte web/src/App.svelte web/src/locales/en.json web/src/locales/gu.json web/src/locales/hi.json
git commit -m "feat(web): add Budget Status page (budget-vs-actual per category)"
```

---

## Task 2: Repoint Home/bottom-tab to the status page

**Files:**
- Modify: `web/src/lib/Home.svelte`
- Modify: `web/src/App.svelte`

**Interfaces:**
- Consumes: `/budget-status` route from Task 1.
- Produces: nothing for later tasks.

- [x] **Step 1: Repoint Home's quick action**

In `web/src/lib/Home.svelte`, replace:
```js
    { icon: Wallet, iconBg: 'var(--accent-budget-bg)', iconColor: 'var(--accent-budget)', labelKey: 'home.quick_budget', href: '/budget' },
```
with:
```js
    { icon: Wallet, iconBg: 'var(--accent-budget-bg)', iconColor: 'var(--accent-budget)', labelKey: 'home.quick_budget', href: '/budget-status' },
```

- [x] **Step 2: Repoint the bottom-tab Budget link**

In `web/src/App.svelte`, replace:
```svelte
    <a href="#/budget" aria-current={$route === '/budget' ? 'page' : undefined}>
      <Wallet size={20} aria-hidden="true" />
      <span>{$t('nav.budget')}</span>
    </a>
```
with:
```svelte
    <a href="#/budget-status" aria-current={$route === '/budget-status' ? 'page' : undefined}>
      <Wallet size={20} aria-hidden="true" />
      <span>{$t('nav.budget')}</span>
    </a>
```
(The short `nav.budget` label stays — it reads fine as the generic tab name, matching how the "Home" tab also uses a generic label rather than a route-specific one.)

- [x] **Step 3: Build**

Run: `cd web && bun run build`
Expected: build succeeds.

- [x] **Step 4: Verify with Playwright**

Write `/home/eelfire/.claude/jobs/e9b3ddfb/tmp/pwdriver/budget-repoint-check.mjs`:
```js
import { chromium } from 'playwright';

const BASE = 'http://localhost:5087';
const browser = await chromium.launch();

// Desktop: Home's "View Budget" quick action.
{
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 } });
  await page.goto(`${BASE}/#/`, { waitUntil: 'networkidle' });
  await page.waitForTimeout(300);
  await page.getByText('View Budget', { exact: true }).click();
  await page.waitForTimeout(300);
  console.log(JSON.stringify({ afterQuickAction: page.url() }));
  await page.close();
}

// Mobile: bottom-tab Budget link.
{
  const page = await browser.newPage({ viewport: { width: 390, height: 844 } });
  await page.goto(`${BASE}/#/`, { waitUntil: 'networkidle' });
  await page.waitForTimeout(300);
  await page.locator('.bottom-tabs a', { hasText: 'Budget' }).click();
  await page.waitForTimeout(300);
  console.log(JSON.stringify({ afterBottomTab: page.url() }));
  await page.close();
}

await browser.close();
```

Run: `node /home/eelfire/.claude/jobs/e9b3ddfb/tmp/pwdriver/budget-repoint-check.mjs`
Expected: both URLs end in `#/budget-status`.

- [x] **Step 5: Commit**

```bash
git add web/src/lib/Home.svelte web/src/App.svelte
git commit -m "feat(web): point Home/bottom-tab Budget links at the status page"
```

---

## Task 3: Tier 3 design-token pass on shared CSS

**Files:**
- Modify: `web/src/app.css`

**Interfaces:**
- Consumes: `--negative`, `--positive`, `--neutral-300`, `--radius-md`, `--space-3`, `--space-4`, `--space-6` from `web/src/design-tokens.css` (already defined, no changes needed there).
- Produces: nothing for later tasks — this is a leaf CSS change.

- [x] **Step 1: Swap spacing values with exact token matches**

In `web/src/app.css`, replace:
```css
header {
  grid-column: 1 / -1;
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0.75rem 1.5rem;
  border-bottom: 1px solid var(--pico-muted-border-color);
}
```
with:
```css
header {
  grid-column: 1 / -1;
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: var(--space-3) var(--space-6);
  border-bottom: 1px solid var(--pico-muted-border-color);
}
```

Replace:
```css
aside {
  padding: 1rem 0.75rem;
  border-right: 1px solid var(--pico-muted-border-color);
  overflow-y: auto;
  min-height: 0;
}
```
with:
```css
aside {
  padding: var(--space-4) var(--space-3);
  border-right: 1px solid var(--pico-muted-border-color);
  overflow-y: auto;
  min-height: 0;
}
```

Replace:
```css
main {
  padding: 1.5rem;
  overflow-x: auto;
  overflow-y: auto;
  min-height: 0;
}
```
with:
```css
main {
  padding: var(--space-6);
  overflow-x: auto;
  overflow-y: auto;
  min-height: 0;
}
```

Replace:
```css
.field-row {
  display: flex;
  flex-wrap: wrap;
  gap: 0.75rem;
  align-items: end;
}
```
with:
```css
.field-row {
  display: flex;
  flex-wrap: wrap;
  gap: var(--space-3);
  align-items: end;
}
```

Replace:
```css
.secondary-form {
  display: flex;
  align-items: end;
  gap: 0.75rem;
}
```
with:
```css
.secondary-form {
  display: flex;
  align-items: end;
  gap: var(--space-3);
}
```

- [x] **Step 2: Swap semantic colors with the app's own tokens**

Replace:
```css
.error {
  color: #d33;
}

.success {
  color: var(--pico-ins-color, #2a7);
}

.muted {
  color: var(--pico-muted-color);
}
```
with:
```css
.error {
  color: var(--negative);
}

.success {
  color: var(--positive);
}

.muted {
  color: var(--neutral-300);
}
```

Replace:
```css
.balance-line.balanced {
  color: var(--pico-ins-color, #2a7);
}

.balance-line.unbalanced {
  color: #d33;
}
```
with:
```css
.balance-line.balanced {
  color: var(--positive);
}

.balance-line.unbalanced {
  color: var(--negative);
}
```

- [x] **Step 3: Swap .result's spacing/radius**

Replace:
```css
.result {
  white-space: pre-wrap;
  background: var(--pico-code-background-color);
  padding: 1rem;
  border-radius: var(--pico-border-radius);
  max-height: 60vh;
  overflow: auto;
}
```
with:
```css
.result {
  white-space: pre-wrap;
  background: var(--pico-code-background-color);
  padding: var(--space-4);
  border-radius: var(--radius-md);
  max-height: 60vh;
  overflow: auto;
}
```

- [x] **Step 4: Build**

Run: `cd web && bun run build`
Expected: build succeeds.

- [x] **Step 5: Verify with Playwright**

Write `/home/eelfire/.claude/jobs/e9b3ddfb/tmp/pwdriver/tier3-css-check.mjs`:
```js
import { chromium } from 'playwright';

const BASE = 'http://localhost:5087';
const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1280, height: 900 } });

for (const route of ['/tax-capital-gains', '/sync-zerodha', '/setup', '/journal-entry']) {
  const errors = [];
  page.on('pageerror', (e) => errors.push(e.message));
  await page.goto(`${BASE}/#${route}`, { waitUntil: 'networkidle' });
  await page.waitForTimeout(300);
  console.log(JSON.stringify({ route, errors }));
}

// Confirm .error actually resolves to the --negative token, not a stray hardcoded color.
await page.goto(`${BASE}/#/tax-capital-gains`, { waitUntil: 'networkidle' });
const errorColor = await page.evaluate(() => {
  const probe = document.createElement('p')
  probe.className = 'error'
  document.body.appendChild(probe)
  const c = getComputedStyle(probe).color
  probe.remove()
  return c
});
console.log(JSON.stringify({ errorColor }));

await page.screenshot({ path: '/tmp/claude-1000/-home-eelfire-ouch-dokfin/e9b3ddfb-ac35-4a9d-95da-f390938168bb/scratchpad/tier3-setup.png' });
await page.goto(`${BASE}/#/setup`, { waitUntil: 'networkidle' });
await page.screenshot({ path: '/tmp/claude-1000/-home-eelfire-ouch-dokfin/e9b3ddfb-ac35-4a9d-95da-f390938168bb/scratchpad/tier3-setup.png' });

await browser.close();
```

Run: `node /home/eelfire/.claude/jobs/e9b3ddfb/tmp/pwdriver/tier3-css-check.mjs`
Expected: every route logs an empty `errors` array; `errorColor` is the rendered RGB form of `#DC2626` (i.e. `"rgb(220, 38, 38)"`), proving the CSS variable resolved correctly instead of silently falling back to transparent/black on a typo. Then read the `/tmp/.../tier3-setup.png` screenshot to visually spot-check nothing broke.

- [x] **Step 6: Commit**

```bash
git add web/src/app.css
git commit -m "style(web): Tier 3 pages inherit design tokens via shared app.css classes"
```

---

## Task 4: AccountSelect → ChipPicker, drop dead required props

**Files:**
- Modify: `web/src/lib/AccountSelect.svelte`
- Modify: `web/src/lib/JournalEntryPage.svelte`

**Interfaces:**
- Consumes: `ChipPicker.svelte`'s existing `{options, value=$bindable('')}`.
- Produces: `AccountSelect` keeps its existing public props `{bookId='', value=$bindable(''), label}` — `required` is dropped (same rationale as `EntitySelect`/`BookSelect` in Tier 2: `JournalEntryPage`'s own `submit()` already validates required fields independently).

- [x] **Step 1: Rewrite AccountSelect.svelte**

```svelte
<script>
  import { loadAccounts } from './references.js'
  import ChipPicker from './ChipPicker.svelte'

  let { bookId = '', value = $bindable(''), label = 'Account' } = $props()
  let options = $state([])

  $effect(() => {
    if (!bookId) {
      options = []
      return
    }
    loadAccounts(bookId).then((rows) => {
      options = rows.map((r) => ({ id: r.id, label: r.name ?? r.id }))
    })
  })
</script>

<div class="field-label">{label}</div>
<ChipPicker bind:value {options} />
```

- [x] **Step 2: Drop the dead `required` prop in JournalEntryPage.svelte**

Replace:
```svelte
        <BookSelect bind:value={bookId} required label={$t('journal_entry.field.book_id')} />
```
with:
```svelte
        <BookSelect bind:value={bookId} label={$t('journal_entry.field.book_id')} />
```

Replace:
```svelte
        <AccountSelect bookId={bookId} bind:value={line.account_id} required label={$t('journal_entry.field.account_id')} />
```
with:
```svelte
        <AccountSelect bookId={bookId} bind:value={line.account_id} label={$t('journal_entry.field.account_id')} />
```

- [x] **Step 3: Build**

Run: `cd web && bun run build`
Expected: build succeeds.

- [x] **Step 4: Verify with Playwright**

Confirm a book with at least one account exists (the scratch server should still have `book-verify`/`acct-verify` from the Tier 2 plan's Task 5 verification, since it's the same long-running process):
```bash
curl -s -X POST http://localhost:5087/api/exec -H "Content-Type: application/json" -d '{"args":["ledger","book","list"]}'
```
If that returns `[]` (fresh server), seed one before continuing:
```bash
curl -s -X POST http://localhost:5087/api/exec -H "Content-Type: application/json" -d '{"args":["entity","create","--id","ent-je-verify","--name","JE Verify","--type","individual"]}'
curl -s -X POST http://localhost:5087/api/exec -H "Content-Type: application/json" -d '{"args":["ledger","book","create","--id","book-je-verify","--name","JE Verify Book","--entity-id","ent-je-verify"]}'
curl -s -X POST http://localhost:5087/api/exec -H "Content-Type: application/json" -d '{"args":["ledger","account","create","--id","acct-je-verify","--book","book-je-verify","--name","JE Verify Account","--type","asset"]}'
```

Write `/home/eelfire/.claude/jobs/e9b3ddfb/tmp/pwdriver/journal-accountselect-check.mjs`:
```js
import { chromium } from 'playwright';

const BASE = 'http://localhost:5087';
const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1280, height: 900 } });

await page.goto(`${BASE}/#/journal-entry`, { waitUntil: 'networkidle' });
await page.waitForTimeout(300);

const formSelectCount = await page.locator('form select').count();
console.log(JSON.stringify({ formSelectCount, note: 'the side dropdown (debit/credit) is expected to remain a native <select> — only book/account pickers convert' }));

// Pick a book chip, then confirm account chips populate for it.
await page.locator('.chip').first().click();
await page.waitForTimeout(400);
const chipCountAfterBook = await page.locator('.chip').count();
console.log(JSON.stringify({ chipCountAfterBook }));

await browser.close();
```

Run: `node /home/eelfire/.claude/jobs/e9b3ddfb/tmp/pwdriver/journal-accountselect-check.mjs`
Expected: `formSelectCount === 2` (the two debit/credit `side` dropdowns, one per line — those are untouched native `<select>`s), and `chipCountAfterBook` increases after picking a book (book chips plus now-populated account chips for both lines), proving `AccountSelect`'s reactive `$effect` on `bookId` still works through the chip-based `BookSelect`.

- [x] **Step 5: Commit**

```bash
git add web/src/lib/AccountSelect.svelte web/src/lib/JournalEntryPage.svelte
git commit -m "feat(web): AccountSelect uses ChipPicker instead of <select>"
```

---

## Task 5: Full regression sweep

**Files:** none (verification only)

**Interfaces:** none.

- [x] **Step 1: Add /budget-status to the route sweep list**

In `/home/eelfire/.claude/jobs/e9b3ddfb/tmp/pwdriver/final-sweep.mjs`, replace:
```js
  '/retirement', '/snapshot', '/backup', '/tax-capital-gains', '/tax-itr', '/tax-80c', '/tax-80d',
```
with:
```js
  '/retirement', '/snapshot', '/backup', '/budget-status', '/tax-capital-gains', '/tax-itr', '/tax-80c', '/tax-80d',
```

- [x] **Step 2: Run the full route sweep**

Run: `node /home/eelfire/.claude/jobs/e9b3ddfb/tmp/pwdriver/final-sweep.mjs`
Expected: `All routes clean at both viewports (38 routes x 2).`

- [x] **Step 3: Run cargo test (hygiene check — no Rust was touched)**

Run: `cargo test`
Expected: all tests pass, no failures.

- [x] **Step 4: Mark this plan complete**

In `docs/superpowers/plans/2026-07-09-web-ux-budget-status-tier3.md`, change every `- [x]` to `- [x]`.

- [x] **Step 5: Commit**

```bash
git add docs/superpowers/plans/2026-07-09-web-ux-budget-status-tier3.md /home/eelfire/.claude/jobs/e9b3ddfb/tmp/pwdriver/final-sweep.mjs
git commit -m "docs: mark Budget Status + Tier 3 plan complete"
```
