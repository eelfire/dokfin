# Tier 2 Systematic UX Upgrade Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [x]`) syntax for tracking.

**Goal:** Upgrade the shared `DomainPage.svelte` (and the `EntitySelect`/`BookSelect` components it uses) from raw `<table>` + `<select>`/text-ID inputs to `ListRow` + `ChipPicker`, so every CRUD page it drives inherits the guided, non-spreadsheet UI in one change, per the "Tier 2 — systematic upgrade" section of `docs/superpowers/specs/2026-07-08-web-ux-redesign-design.md`.

**Architecture:** `DomainPage.svelte` is a single generic component parameterized by a per-domain config object (`web/src/lib/configs/*.js`) — it is the sole renderer for entity, family, goal, budget, budget-contribute, holding, sip, ledger-book, ledger-account, loan, insurance, realestate, invoice, retirement, snapshot, backup. Fixing its list-rendering and its `entity`/`book`/`select` field branches upgrades all of those pages at once. `EntitySelect.svelte`/`BookSelect.svelte` are already-isolated reference-picker components — swapping their internals from `<select>` to `ChipPicker` requires no change at any call site except dropping a now-dead `required` prop. Five configs (`family.js`, `ledger-book.js`, `retirement.js`, `invoice.js`, `entity.js`) declare an `entity_id`/`book_id`/`parent_entity_id` field as `type: 'text'` even though the value is a real entity/book reference — these get corrected to `type: 'entity'`/`type: 'book'` so they route through the picker components instead of asking the user to hand-type an id.

**Tech Stack:** Svelte 5 (runes), existing `ChipPicker.svelte`/`ListRow.svelte` from the Tier 1 build, Vite build, `dokfin serve --static-dir web/dist` serving the built bundle (no server restart needed between UI iterations — only `bun run build` + browser refresh).

## Global Constraints

- No backend/CLI changes — every config already maps to an existing, working CLI command (per spec's "Out of scope: Backend/CLI changes").
- Do not touch `DetailPage.svelte`'s `<table>` rendering or its shared `table-wrap`/`td.muted-col`/`td.primary-col`/`table`/`td` CSS rules in `app.css` — `DetailPage.svelte` (chit-detail, expense-detail, expense-settlement) is out of Tier 2 scope and still depends on those exact classes. Verify with `grep -n "table-wrap\|muted-col\|primary-col" web/src/lib/DetailPage.svelte` before any cleanup.
- Do not add new components for reference types with no existing loader (`holding_id`, `parent_id` on ledger-account, `loan_id`) — out of scope per spec, stays `type: 'text'`.
- Do not touch `sync-epfo`/`sync-zerodha` (`ImportPage.svelte`-driven) — those are Tier 3 (token/spacing only), not Tier 2.
- Every task ends with `bun run build` (from `web/`) and a Playwright check against the already-running scratch server at `http://localhost:5087` (started with `-D` pointed at a tempdir db, never `~/.dokfin/dokfin.db`) — no `cargo` rebuild needed since none of these tasks touch Rust.
- Reuse `/home/eelfire/.claude/jobs/e9b3ddfb/tmp/pwdriver/` (existing `playwright` scratch project) for verification scripts.

---

## Task 1: Fix mistyped entity/book reference fields in configs

**Files:**
- Modify: `web/src/lib/configs/family.js:12`
- Modify: `web/src/lib/configs/ledger-book.js:11`
- Modify: `web/src/lib/configs/retirement.js:10`
- Modify: `web/src/lib/configs/invoice.js:11`
- Modify: `web/src/lib/configs/entity.js:15`

**Interfaces:**
- Consumes: `DomainPage.svelte`'s existing `{#if f.type === 'entity'}` / `{:else if f.type === 'book'}` branches (unchanged in this task — already route to `EntitySelect`/`BookSelect`).
- Produces: nothing new consumed by later tasks; this is a pure data fix.

- [x] **Step 1: Change the five field type declarations**

In `web/src/lib/configs/family.js`, change line 12:
```js
    { name: 'entity_id', labelKey: 'family.field.entity_id', type: 'entity' },
```

In `web/src/lib/configs/ledger-book.js`, change line 11:
```js
    { name: 'entity_id', labelKey: 'ledger_book.field.entity_id', type: 'entity' },
```

In `web/src/lib/configs/retirement.js`, change line 10:
```js
    { name: 'entity_id', labelKey: 'retirement.field.entity_id', type: 'entity' },
```

In `web/src/lib/configs/invoice.js`, change line 11:
```js
    { name: 'book_id', labelKey: 'invoice.field.book_id', type: 'book', required: true, arg: 'book' },
```

In `web/src/lib/configs/entity.js`, change line 15:
```js
    { name: 'parent_entity_id', labelKey: 'entity.field.parent_entity_id', type: 'entity' },
```

- [x] **Step 2: Build**

Run: `cd web && bun run build`
Expected: build succeeds, no errors.

- [x] **Step 3: Verify with Playwright**

Write `/home/eelfire/.claude/jobs/e9b3ddfb/tmp/pwdriver/tier2-task1.mjs`:
```js
import { chromium } from 'playwright';

const BASE = 'http://localhost:5087';
const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1280, height: 900 } });

// Seed one entity so the pickers have something to show.
await page.goto(`${BASE}/#/entity`, { waitUntil: 'networkidle' });
const inputs = await page.$$('form input[type="text"]');
await inputs[0].fill('ent-verify');
await inputs[1].fill('Verify Person');
await page.click('form button[type="submit"]');
await page.waitForTimeout(400);

for (const route of ['/family', '/ledger-book', '/retirement', '/invoice']) {
  await page.goto(`${BASE}/#${route}`, { waitUntil: 'networkidle' });
  await page.waitForTimeout(300);
  const hasSelect = await page.locator('form select').count();
  console.log(JSON.stringify({ route, formSelectCount: hasSelect }));
}

await browser.close();
```

Run: `node /home/eelfire/.claude/jobs/e9b3ddfb/tmp/pwdriver/tier2-task1.mjs`
Expected: each route logs `formSelectCount` >= 1 (the entity/book field now renders as a `<select>` populated from `EntitySelect`/`BookSelect`, not a bare text input) and no errors printed.

- [x] **Step 4: Commit**

```bash
git add web/src/lib/configs/family.js web/src/lib/configs/ledger-book.js web/src/lib/configs/retirement.js web/src/lib/configs/invoice.js web/src/lib/configs/entity.js
git commit -m "fix(web): route entity_id/book_id config fields through the reference pickers"
```

---

## Task 2: EntitySelect/BookSelect → ChipPicker, shared .field-label class

**Files:**
- Modify: `web/src/lib/EntitySelect.svelte`
- Modify: `web/src/lib/BookSelect.svelte`
- Modify: `web/src/lib/DomainPage.svelte` (drop dead `required` prop, add `.field-block` wrapper)
- Modify: `web/src/app.css` (add shared `.field-label`, `.field-row .field-block`)
- Modify: `web/src/lib/AddExpenseSheet.svelte`, `web/src/lib/SplitBillSheet.svelte`, `web/src/lib/ContributeSheet.svelte` (remove now-duplicate scoped `.field-label` rule)

**Interfaces:**
- Consumes: `ChipPicker.svelte`'s existing `{ options, multiple, value = $bindable() }` (from Tier 1).
- Produces: `EntitySelect`/`BookSelect` keep their existing public props `{ value = $bindable(''), label }` — `required` is dropped from both (was already unused for validation; `DomainPage.submit()` validates `f.required` independently of the picker's own HTML attributes).

- [x] **Step 1: Rewrite EntitySelect.svelte**

```svelte
<script>
  import { onMount } from 'svelte'
  import { loadEntities } from './references.js'
  import ChipPicker from './ChipPicker.svelte'

  let { value = $bindable(''), label = 'Entity' } = $props()

  let options = $state([])

  onMount(async () => {
    const rows = await loadEntities()
    options = rows.map((r) => ({ id: r.id, label: r.name ?? r.id }))
  })
</script>

<div class="field-label">{label}</div>
<ChipPicker bind:value {options} />
```

- [x] **Step 2: Rewrite BookSelect.svelte**

```svelte
<script>
  import { onMount } from 'svelte'
  import { loadBooks } from './references.js'
  import ChipPicker from './ChipPicker.svelte'

  let { value = $bindable(''), label = 'Book' } = $props()
  let options = $state([])

  onMount(async () => {
    const rows = await loadBooks()
    options = rows.map((r) => ({ id: r.id, label: r.name ?? r.id }))
  })
</script>

<div class="field-label">{label}</div>
<ChipPicker bind:value {options} />
```

- [x] **Step 3: Add shared CSS to app.css**

Add at the end of `web/src/app.css`:
```css
.field-label {
  font-size: 0.68rem;
  color: var(--neutral-300);
  text-transform: uppercase;
  letter-spacing: 0.04em;
  margin-bottom: var(--space-2);
}

.field-row .field-block {
  flex: 1 1 220px;
}
```

- [x] **Step 4: Remove the now-duplicate scoped `.field-label` rule from the three sheets**

In `web/src/lib/AddExpenseSheet.svelte`, `web/src/lib/SplitBillSheet.svelte`, and `web/src/lib/ContributeSheet.svelte`, delete this block from each component's `<style>` section (identical in all three):
```css
  .field-label {
    font-size: 0.68rem;
    color: var(--neutral-300);
    text-transform: uppercase;
    letter-spacing: 0.04em;
    margin-bottom: var(--space-2);
  }
```
(The class now comes from the global `app.css` added in Step 3 — visually identical, just de-duplicated.)

- [x] **Step 5: Update DomainPage.svelte's entity/book branches**

In `web/src/lib/DomainPage.svelte`, replace:
```svelte
          {#if f.type === 'entity'}
            <EntitySelect bind:value={form[f.name]} required={f.required} label={$t(f.labelKey)} />
          {:else if f.type === 'book'}
            <BookSelect bind:value={form[f.name]} required={f.required} label={$t(f.labelKey)} />
```
with:
```svelte
          {#if f.type === 'entity'}
            <div class="field-block">
              <EntitySelect bind:value={form[f.name]} label={$t(f.labelKey)} />
            </div>
          {:else if f.type === 'book'}
            <div class="field-block">
              <BookSelect bind:value={form[f.name]} label={$t(f.labelKey)} />
            </div>
```

- [x] **Step 6: Build**

Run: `cd web && bun run build`
Expected: build succeeds.

- [x] **Step 7: Verify with Playwright**

Write `/home/eelfire/.claude/jobs/e9b3ddfb/tmp/pwdriver/tier2-task2.mjs`:
```js
import { chromium } from 'playwright';

const BASE = 'http://localhost:5087';
const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1280, height: 900 } });

await page.goto(`${BASE}/#/family`, { waitUntil: 'networkidle' });
await page.waitForTimeout(300);
const chipCount = await page.locator('form .chip').count();
console.log(JSON.stringify({ route: '/family', chipCount }));

// Fill the family form using a chip click for entity_id, then submit and cross-check via API.
const textInputs = await page.$$('form input[type="text"]');
await textInputs[0].fill('fam-verify');
await textInputs[1].fill('Verify Kid');
await textInputs[2].fill('child');
await page.locator('form .chip').first().click();
await page.click('form button[type="submit"]');
await page.waitForTimeout(400);

const res = await page.request.post(`${BASE}/api/exec`, { data: { args: ['family', 'list'] } });
const rows = await res.json();
const created = rows.find((r) => r.id === 'fam-verify');
console.log(JSON.stringify({ created, hasEntityId: !!created?.entity_id }));

await browser.close();
```

Run: `node /home/eelfire/.claude/jobs/e9b3ddfb/tmp/pwdriver/tier2-task2.mjs`
Expected: `chipCount >= 1`, and `created.entity_id` is a non-empty string matching the entity seeded in Task 1 (proves the chip click actually bound the value and flowed through to the CLI command).

- [x] **Step 8: Commit**

```bash
git add web/src/lib/EntitySelect.svelte web/src/lib/BookSelect.svelte web/src/lib/DomainPage.svelte web/src/app.css web/src/lib/AddExpenseSheet.svelte web/src/lib/SplitBillSheet.svelte web/src/lib/ContributeSheet.svelte
git commit -m "feat(web): EntitySelect/BookSelect use ChipPicker instead of <select>"
```

---

## Task 3: DomainPage 'select' fields → ChipPicker

**Files:**
- Modify: `web/src/lib/DomainPage.svelte`

**Interfaces:**
- Consumes: `.field-block`/`.field-label` from Task 2, `ChipPicker` from Tier 1.
- Produces: nothing new for later tasks.

- [x] **Step 1: Import ChipPicker**

In `web/src/lib/DomainPage.svelte`, add to the script imports:
```js
  import ChipPicker from './ChipPicker.svelte'
```

- [x] **Step 2: Replace the select-type branch**

Replace:
```svelte
          {:else if f.type === 'select'}
            <label>
              {$t(f.labelKey)}
              <select bind:value={form[f.name]} required={f.required}>
                <option value="">—</option>
                {#each f.options as opt (opt)}
                  <option value={opt}>{opt}</option>
                {/each}
              </select>
            </label>
```
with:
```svelte
          {:else if f.type === 'select'}
            <div class="field-block">
              <div class="field-label">{$t(f.labelKey)}</div>
              <ChipPicker
                bind:value={form[f.name]}
                options={f.options.map((opt) => ({ id: opt, label: opt }))}
              />
            </div>
```

- [x] **Step 3: Build**

Run: `cd web && bun run build`
Expected: build succeeds.

- [x] **Step 4: Verify with Playwright**

Write `/home/eelfire/.claude/jobs/e9b3ddfb/tmp/pwdriver/tier2-task3.mjs`:
```js
import { chromium } from 'playwright';

const BASE = 'http://localhost:5087';
const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1280, height: 900 } });

await page.goto(`${BASE}/#/entity`, { waitUntil: 'networkidle' });
await page.waitForTimeout(300);
const formSelectCount = await page.locator('form select').count();
const chipCount = await page.locator('form .chip').count();
console.log(JSON.stringify({ route: '/entity', formSelectCount, chipCount }));

// entity.type has 4 options (individual/huf/company/trust) — all as chips now.
const textInputs = await page.$$('form input[type="text"]');
await textInputs[0].fill('ent-select-verify');
await textInputs[1].fill('Select Verify');
await page.getByText('company', { exact: true }).click();
await page.click('form button[type="submit"]');
await page.waitForTimeout(400);

const res = await page.request.post(`${BASE}/api/exec`, { data: { args: ['entity', 'list'] } });
const rows = await res.json();
const created = rows.find((r) => r.id === 'ent-select-verify');
console.log(JSON.stringify({ created }));

await browser.close();
```

Run: `node /home/eelfire/.claude/jobs/e9b3ddfb/tmp/pwdriver/tier2-task3.mjs`
Expected: `formSelectCount === 0` (no native `<select>` left in the create form), `chipCount >= 4`, and `created.type === 'company'`.

- [x] **Step 5: Commit**

```bash
git add web/src/lib/DomainPage.svelte
git commit -m "feat(web): DomainPage select fields use ChipPicker"
```

---

## Task 4: DomainPage row list: `<table>` → `ListRow`

**Files:**
- Modify: `web/src/lib/DomainPage.svelte`

**Interfaces:**
- Consumes: `ListRow.svelte`'s existing `{ icon, iconBg, iconColor, title, subtitle, value }` props (from Tier 1).
- Produces: nothing new for later tasks. Does NOT touch `app.css`'s `table`/`td`/`th.muted-col`/`td.primary-col`/`table-wrap` rules — `DetailPage.svelte` still uses them (verify below before assuming otherwise).

- [x] **Step 1: Confirm DetailPage still needs the table CSS (do not delete it)**

Run: `grep -n "table-wrap\|muted-col\|primary-col" web/src/lib/DetailPage.svelte`
Expected: several matches — confirms `app.css`'s table rules must stay untouched by this task.

- [x] **Step 2: Add ListRow import and row-summary helpers**

In `web/src/lib/DomainPage.svelte`, add to imports:
```js
  import ListRow from './ListRow.svelte'
```

Add after the existing `cell()` function:
```js
  function rowSubtitle(row) {
    const sub = columns.find((c) => c !== primaryCol && isMuted(c))
    return sub ? cell(row[sub]) : ''
  }

  function rowValue(row) {
    const numCol = columns.find((c) => c !== primaryCol && typeof row[c] === 'number')
    return numCol !== undefined ? cell(row[numCol]) : ''
  }
```

- [x] **Step 3: Replace the table markup with ListRow**

Replace:
```svelte
  {#if rows.length}
    <div class="table-wrap">
      <table>
        <thead>
          <tr>{#each columns as c (c)}<th class:muted-col={isMuted(c)}>{c}</th>{/each}</tr>
        </thead>
        <tbody>
          {#each rows as row, i (row.id ?? i)}
            <tr>
              {#each columns as c (c)}
                <td
                  title={row[c] ?? ''}
                  class:muted-col={isMuted(c)}
                  class:primary-col={c === primaryCol}
                  class:num={typeof row[c] === 'number'}
                >{cell(row[c])}</td>
              {/each}
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {:else if !loading}
    <p class="muted">{$t('common.empty')}</p>
  {/if}
```
with:
```svelte
  {#if rows.length}
    {#each rows as row, i (row.id ?? i)}
      <ListRow
        icon={config.icon}
        title={cell(row[primaryCol])}
        subtitle={rowSubtitle(row)}
        value={rowValue(row)}
      />
    {/each}
  {:else if !loading}
    <p class="muted">{$t('common.empty')}</p>
  {/if}
```

- [x] **Step 4: Build**

Run: `cd web && bun run build`
Expected: build succeeds.

- [x] **Step 5: Verify with Playwright**

Write `/home/eelfire/.claude/jobs/e9b3ddfb/tmp/pwdriver/tier2-task4.mjs`:
```js
import { chromium } from 'playwright';

const BASE = 'http://localhost:5087';
const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1280, height: 900 } });

for (const route of ['/family', '/entity', '/goal']) {
  await page.goto(`${BASE}/#${route}`, { waitUntil: 'networkidle' });
  await page.waitForTimeout(300);
  const tableCount = await page.locator('table').count();
  const listRowCount = await page.locator('.list-row').count();
  console.log(JSON.stringify({ route, tableCount, listRowCount }));
}

// DetailPage routes must still render their table.
await page.goto(`${BASE}/#/expense-detail`, { waitUntil: 'networkidle' });
await page.waitForTimeout(300);
console.log(JSON.stringify({ route: '/expense-detail', note: 'DetailPage unaffected, no assertion needed' }));

await page.screenshot({ path: '/tmp/claude-1000/-home-eelfire-ouch-dokfin/e9b3ddfb-ac35-4a9d-95da-f390938168bb/scratchpad/tier2-family-listrow.png', fullPage: true });

await browser.close();
```

Run: `node /home/eelfire/.claude/jobs/e9b3ddfb/tmp/pwdriver/tier2-task4.mjs`
Expected: for `/family` and `/entity` (which have rows from earlier tasks' verification), `tableCount === 0` and `listRowCount >= 1`. `/goal` may show `listRowCount: 0` if empty (no goals created) — that's fine, not a failure. Then read the screenshot and visually confirm rows render as cards, not a table.

- [x] **Step 6: Commit**

```bash
git add web/src/lib/DomainPage.svelte
git commit -m "feat(web): DomainPage row list uses ListRow instead of <table>"
```

---

## Task 5: ledger-account's listFilter → BookSelect, auto-refresh

**Files:**
- Modify: `web/src/lib/DomainPage.svelte`

**Interfaces:**
- Consumes: `BookSelect` (Task 2), `.field-block` (Task 2).
- Produces: nothing new for later tasks. `web/src/lib/configs/ledger-account.js` is unchanged — its `listFilter: { name: 'book_id', ... }` shape is still what this task reads.

- [x] **Step 1: Make refresh() reactive to filterValue, drop the manual load button**

In `web/src/lib/DomainPage.svelte`, replace the effect:
```svelte
  $effect(() => {
    void config
    refresh()
  })
```
with:
```svelte
  $effect(() => {
    void config
    void filterValue
    refresh()
  })
```

- [x] **Step 2: Replace the secondary-form text input with BookSelect**

Replace:
```svelte
  {#if config.listFilter}
    <form class="secondary-form" onsubmit={(e) => { e.preventDefault(); refresh() }}>
      <label>
        {$t(config.listFilter.labelKey)}
        <input type="text" bind:value={filterValue} required />
      </label>
      <button type="submit" class="outline secondary">{$t('action.load')}</button>
    </form>
  {/if}
```
with:
```svelte
  {#if config.listFilter}
    <div class="field-block">
      <BookSelect bind:value={filterValue} label={$t(config.listFilter.labelKey)} />
    </div>
  {/if}
```

- [x] **Step 3: Build**

Run: `cd web && bun run build`
Expected: build succeeds.

- [x] **Step 4: Verify with Playwright**

Write `/home/eelfire/.claude/jobs/e9b3ddfb/tmp/pwdriver/tier2-task5.mjs`:
```js
import { chromium } from 'playwright';

const BASE = 'http://localhost:5087';
const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1280, height: 900 } });

await page.goto(`${BASE}/#/ledger-account`, { waitUntil: 'networkidle' });
await page.waitForTimeout(300);
const chipCount = await page.locator('.chip').count();
console.log(JSON.stringify({ route: '/ledger-account', chipCount }));

if (chipCount > 0) {
  await page.locator('.chip').first().click();
  await page.waitForTimeout(400);
  const listRowCount = await page.locator('.list-row').count();
  console.log(JSON.stringify({ afterChipClick: true, listRowCount }));
}

await browser.close();
```

Run: `node /home/eelfire/.claude/jobs/e9b3ddfb/tmp/pwdriver/tier2-task5.mjs`
Expected: `chipCount >= 1` (books exist from prior verification steps / Setup), and clicking a chip triggers an automatic reload (no separate "Load" button needed) — `listRowCount` reflects that book's accounts (0 or more, both fine — the point is no crash and no leftover `input[required]` blocking it).

- [x] **Step 5: Commit**

```bash
git add web/src/lib/DomainPage.svelte
git commit -m "feat(web): ledger-account book filter uses BookSelect, auto-refreshes"
```

---

## Task 6: Full regression sweep

**Files:** none (verification only)

**Interfaces:** none.

- [x] **Step 1: Run the full route sweep**

Run: `node /home/eelfire/.claude/jobs/e9b3ddfb/tmp/pwdriver/final-sweep.mjs`
Expected: `All routes clean at both viewports (37 routes x 2).`

- [x] **Step 2: Run cargo test (hygiene check — no Rust was touched, but confirm no accidental drift)**

Run: `cargo test`
Expected: all tests pass (66/66 or current count), no failures.

- [x] **Step 3: Mark this plan complete**

In `docs/superpowers/plans/2026-07-09-web-ux-tier2-rollout.md`, change every `- [x]` to `- [x]`.

- [x] **Step 4: Commit**

```bash
git add docs/superpowers/plans/2026-07-09-web-ux-tier2-rollout.md
git commit -m "docs: mark Tier 2 rollout plan complete"
```
