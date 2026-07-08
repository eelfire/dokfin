# Web UX Redesign — Responsive Nav/Shell Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [x]`) syntax for tracking.

**Goal:** Replace the always-visible 230px sidebar (which eats most of a phone screen — confirmed by an earlier mobile screenshot where activity titles truncated to "c.", "f.", "m.") with a responsive shell: bottom tabs + a full-page "More" menu on mobile, a sidebar with pinned quick actions on desktop. This was flagged as a baseline requirement during brainstorming ("both roughly equally" — phone and laptop), not a nice-to-have.

**Architecture:** The guided-flow sheets (`AddExpenseSheet`/`SplitBillSheet`/`ContributeSheet`, built in the guided-flows plan) currently live inside `Home.svelte` with page-local state. The desktop sidebar's quick actions need to open the *same* sheets from *any* page, so this plan lifts that state to `App.svelte` — the one place mounted regardless of route — and `Home.svelte` becomes a prop-driven consumer instead of an owner. A shared `NavList.svelte` (extracted from the current `<aside>` markup) renders the grouped domain list in two places: the desktop sidebar and a new mobile-only `/more` page, so the grouping logic isn't duplicated.

**Tech Stack:** Svelte 5, CSS media queries against a single 768px breakpoint (mobile vs. desktop), no new dependencies.

## Global Constraints

- No `/api/exec` contract changes.
- Frontend changes verified in a real browser at both a mobile (480px) and desktop (1280px) viewport — this is the whole point of the plan, so every task's verification must check both.
- Reuse design tokens from the foundation plan; no new ad hoc colors/spacing.
- The existing `groups`/`pages` structure in `App.svelte` is the source of truth for navigation — this plan changes how it's *rendered*, not what's in it.

---

### Task 1: Lift quick-action state from `Home.svelte` to `App.svelte`

**Problem:** Today, `primaryBookId` and the three sheets' open/closed state live inside `Home.svelte`. If a desktop sidebar button (rendered by `App.svelte`, visible on every page) needs to open `AddExpenseSheet` while the user is on `/chit`, `Home.svelte` isn't even mounted — there's nothing to hold that state.

**Design:** `App.svelte` resolves `primaryBookId` once at startup (independent of routing) and owns the three sheets + their open state, rendering them once outside the routed `<main>` content so they're reachable from anywhere. `Home.svelte` no longer resolves anything itself — it receives `primaryBookId` as a prop and three callback props (`onAddExpense`/`onSplitBill`/`onContribute`) to trigger the (now-shared) sheets. Staleness after a save is handled generically: a `refreshTick` counter increments on every `onSaved`, and participates in the `{#key}` block that already wraps `<main>` — whatever page is currently showing remounts and refetches its own data, the same mechanism that already makes route changes fetch fresh data.

**Files:**
- Modify: `web/src/App.svelte`
- Modify: `web/src/lib/Home.svelte`

**Interfaces:**
- Consumes: `AddExpenseSheet`, `SplitBillSheet`, `ContributeSheet` (existing, from the guided-flows plan) — unchanged props.
- Produces: `Home.svelte`'s new prop shape: `{ primaryBookId, onAddExpense, onSplitBill, onContribute }`.

- [x] **Step 1: Move the sheets and their state into `App.svelte`**

In `web/src/App.svelte`, add to the imports:

```js
  import { exec } from './lib/api'
  import AddExpenseSheet from './lib/AddExpenseSheet.svelte'
  import SplitBillSheet from './lib/SplitBillSheet.svelte'
  import ContributeSheet from './lib/ContributeSheet.svelte'
```

After the `iconFor` function, before the `</script>` tag, add:

```js
  let primaryBookId = $state('')
  let addExpenseOpen = $state(false)
  let splitBillOpen = $state(false)
  let contributeOpen = $state(false)
  let refreshTick = $state(0)

  // Resolved once at startup, independent of routing, so sidebar quick actions
  // work from any page — not just Home. "Most active book" mirrors what Home's
  // activity feed shows; a book switcher is out of scope (see the foundation plan).
  async function resolvePrimaryBook() {
    const books = await exec(['ledger', 'book', 'list']).catch(() => [])
    if (!Array.isArray(books) || !books.length) return
    const perBook = await Promise.all(
      books.map((b) => exec(['ledger', 'entry', 'list', '--book', b.id]).catch(() => []))
    )
    let bestIdx = 0
    for (let i = 1; i < perBook.length; i++) {
      if ((perBook[i]?.length ?? 0) > (perBook[bestIdx]?.length ?? 0)) bestIdx = i
    }
    primaryBookId = books[bestIdx].id
  }
  resolvePrimaryBook()

  function onSaved() {
    refreshTick += 1
  }
```

- [x] **Step 2: Render the sheets once, outside the routed content**

Change:

```svelte
  <main>
    {#key $route}
```

to:

```svelte
  <main>
    {#key $route + '-' + refreshTick}
```

Right after the closing `</main>` tag (still inside `.layout`), add:

```svelte
  <AddExpenseSheet bind:open={addExpenseOpen} bookId={primaryBookId} {onSaved} />
  <SplitBillSheet bind:open={splitBillOpen} {onSaved} />
  <ContributeSheet bind:open={contributeOpen} {onSaved} />
```

- [x] **Step 3: Pass the new props to `Home`**

Change:

```svelte
      {:else}
        <Home />
      {/if}
```

to:

```svelte
      {:else}
        <Home
          {primaryBookId}
          onAddExpense={() => { addExpenseOpen = true }}
          onSplitBill={() => { splitBillOpen = true }}
          onContribute={() => { contributeOpen = true }}
        />
      {/if}
```

- [x] **Step 4: Simplify `Home.svelte` to consume the new props**

In `web/src/lib/Home.svelte`, replace the whole `<script>` block with:

```svelte
<script>
  import { t, locale } from './i18n'
  import { exec } from './api'
  import { money } from './format.js'
  import HeroStat from './HeroStat.svelte'
  import QuickActionGrid from './QuickActionGrid.svelte'
  import ListRow from './ListRow.svelte'
  import { ShoppingCart, Receipt, HandCoins, Wallet } from 'lucide-svelte'

  let { primaryBookId, onAddExpense, onSplitBill, onContribute } = $props()

  let report = $state(null)
  let allocation = $state({})
  let snapshots = $state([])
  let activity = $state([])
  let error = $state('')

  const actions = [
    { icon: ShoppingCart, iconBg: 'var(--accent-expense-bg)', iconColor: 'var(--accent-expense)', labelKey: 'home.quick_add_expense', onClick: () => onAddExpense() },
    { icon: Receipt, iconBg: 'var(--accent-split-bg)', iconColor: 'var(--accent-split)', labelKey: 'home.quick_split', onClick: () => onSplitBill() },
    { icon: HandCoins, iconBg: 'var(--accent-contribute-bg)', iconColor: 'var(--accent-contribute)', labelKey: 'home.quick_contribute', onClick: () => onContribute() },
    { icon: Wallet, iconBg: 'var(--accent-budget-bg)', iconColor: 'var(--accent-budget)', labelKey: 'home.quick_budget', href: '/budget' },
  ]

  async function load() {
    try {
      const [nw, alloc, history] = await Promise.all([
        exec(['report', 'networth']),
        exec(['report', 'allocation']),
        exec(['snapshot', 'history', '--limit', '5']),
      ])
      report = nw
      allocation = alloc?.allocation ?? {}
      snapshots = Array.isArray(history) ? history : []
    } catch (e) {
      error = e.message
    }
  }

  $effect(() => {
    if (!primaryBookId) return
    exec(['ledger', 'entry', 'list', '--book', primaryBookId])
      .then((entries) => { activity = (Array.isArray(entries) ? entries : []).slice(0, 8) })
      .catch(() => { activity = [] })
  })

  load()
</script>
```

Then remove the now-unused `<AddExpenseSheet .../>`, `<SplitBillSheet .../>`, `<ContributeSheet .../>` lines from the markup below `<QuickActionGrid {actions} />` (they're rendered by `App.svelte` now) — everything else in the `<section>` markup (the `HeroStat`, the activity/allocation/snapshot `ListRow` blocks) stays exactly as it was.

- [x] **Step 5: Build and fix any errors**

Run: `cd web && bun run build`
Expected: builds clean.

- [x] **Step 6: Manual verification**

Follow Task 5's browser verification for this specific change (don't duplicate it here) — this step exists so the task isn't marked done on a build pass alone; confirm Home still loads and a quick action still opens a sheet before moving to Task 2.

- [x] **Step 7: Commit**

```bash
git add web/src/App.svelte web/src/lib/Home.svelte
git commit -m "refactor(web): lift quick-action sheets from Home to App shell

Home.svelte owned primaryBookId resolution and the three guided-flow
sheets' open state, which only works if Home is the mounted page.
Moving both up to App.svelte (mounted regardless of route) is what
lets the desktop sidebar's quick actions — Task 4 — open the same
sheets from any page. Staleness after a save is handled generically:
a refreshTick counter joins the existing {#key \$route} block, so
whatever page is showing remounts and refetches, the same mechanism
route changes already use."
```

---

### Task 2: Extract `NavList.svelte`

Pure refactor — same markup, same behavior, just pulled out so Task 3's mobile "More" page can reuse it instead of duplicating the grouped-list rendering.

**Files:**
- Create: `web/src/lib/NavList.svelte`
- Modify: `web/src/App.svelte`

**Interfaces:**
- Produces: `<NavList {groups} {pages} currentRoute={$route} {iconFor} />`

- [x] **Step 1: Write the component**

```svelte
<!-- web/src/lib/NavList.svelte -->
<script>
  import { t } from './i18n'

  let { groups, pages, currentRoute, iconFor } = $props()
</script>

<nav>
  {#each groups as g (g.labelKey ?? 'home')}
    {#if g.labelKey}<small>{$t(g.labelKey)}</small>{/if}
    <ul>
      {#each g.paths as path (path)}
        {@const Icon = iconFor(path)}
        <li>
          <a href={`#${path}`} aria-current={currentRoute === path ? 'page' : undefined}>
            {#if Icon}<Icon size={16} aria-hidden="true" />{/if}
            <span>{$t(pages[path].navKey)}</span>
          </a>
        </li>
      {/each}
    </ul>
  {/each}
</nav>
```

- [x] **Step 2: Use it in `App.svelte`'s existing `<aside>`**

Change:

```svelte
  <aside>
    <nav>
      {#each groups as g (g.labelKey ?? 'home')}
        {#if g.labelKey}<small>{$t(g.labelKey)}</small>{/if}
        <ul>
          {#each g.paths as path (path)}
            {@const Icon = iconFor(path)}
            <li>
              <a href={`#${path}`} aria-current={$route === path ? 'page' : undefined}>
                {#if Icon}<Icon size={16} aria-hidden="true" />{/if}
                <span>{$t(pages[path].navKey)}</span>
              </a>
            </li>
          {/each}
        </ul>
      {/each}
    </nav>
  </aside>
```

to:

```svelte
  <aside>
    <NavList {groups} {pages} currentRoute={$route} {iconFor} />
  </aside>
```

Add the import: `import NavList from './lib/NavList.svelte'`.

- [x] **Step 3: Build and verify no visual change**

Run: `cd web && bun run build`, then check the sidebar at desktop width still renders identically (same grouped list, same active-route highlighting) — this is a pure extraction, any difference is a bug.

- [x] **Step 4: Commit**

```bash
git add web/src/lib/NavList.svelte web/src/App.svelte
git commit -m "refactor(web): extract NavList component from App's sidebar

Pure extraction, no behavior change — Task 3's mobile 'More' page
reuses this instead of duplicating the grouped nav rendering."
```

---

### Task 3: Mobile responsive shell (bottom tabs + "/more" page)

**Files:**
- Modify: `web/src/App.svelte`
- Modify: `web/src/app.css`
- Modify: `web/src/locales/en.json`, `web/src/locales/gu.json`, `web/src/locales/hi.json` (add `nav.more`)

**Interfaces:**
- Produces: a new `/more` route in `App.svelte`'s `pages` map, rendering `NavList` full-page.

- [x] **Step 1: Add the `nav.more` translation key**

`en.json`, next to `"nav.home"`:
```json
  "nav.more": "More",
```
`gu.json`:
```json
  "nav.more": "વધુ",
```
`hi.json`:
```json
  "nav.more": "अधिक",
```

- [x] **Step 2: Add the `/more` route**

In `web/src/App.svelte`, add the import: `import { LayoutGrid } from 'lucide-svelte'` (alongside the existing `Home as HomeIcon, FilePlus2, Sparkles` import — add `LayoutGrid` to that same import line).

In the `pages` map, add after `'/setup'`:

```js
    '/more': { more: true, navKey: 'nav.more', icon: LayoutGrid },
```

In the routing `{#if}` chain inside `<main>`, add a branch:

```svelte
      {:else if current.more}
        <NavList {groups} {pages} currentRoute={$route} {iconFor} />
```

(place it anywhere in the `{:else if}` chain before the final `{:else}<Home ... />{/if}`)

- [x] **Step 3: Add the bottom tab bar**

In `web/src/App.svelte`'s markup, right after the closing `</aside>` tag, add:

```svelte
  <nav class="bottom-tabs">
    <a href="#/" aria-current={$route === '/' ? 'page' : undefined}>
      <HomeIcon size={20} aria-hidden="true" />
      <span>{$t('nav.home')}</span>
    </a>
    <a href="#/budget" aria-current={$route === '/budget' ? 'page' : undefined}>
      <Wallet size={20} aria-hidden="true" />
      <span>{$t('nav.budget')}</span>
    </a>
    <a href="#/more" aria-current={$route === '/more' ? 'page' : undefined}>
      <LayoutGrid size={20} aria-hidden="true" />
      <span>{$t('nav.more')}</span>
    </a>
  </nav>
```

Add `Wallet` to the existing lucide-svelte import line too.

- [x] **Step 4: Add the responsive CSS**

In `web/src/app.css`, add at the end:

```css
.bottom-tabs {
  display: none;
}

@media (max-width: 767px) {
  .layout {
    grid-template-columns: 1fr;
  }
  aside {
    display: none;
  }
  main {
    padding-bottom: 4.5rem; /* clears the fixed bottom-tabs bar */
  }
  .bottom-tabs {
    display: flex;
    position: fixed;
    bottom: 0;
    left: 0;
    right: 0;
    background: var(--neutral-50, #fff);
    border-top: 1px solid var(--neutral-200, var(--pico-muted-border-color));
    z-index: 10;
  }
  .bottom-tabs a {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 0.2rem;
    padding: 0.5rem 0;
    color: var(--neutral-300, var(--pico-muted-color));
    text-decoration: none;
    font-size: 0.65rem;
  }
  .bottom-tabs a[aria-current='page'] {
    color: var(--neutral-900, var(--pico-primary));
    font-weight: 700;
  }
}
```

- [x] **Step 5: Build**

Run: `cd web && bun run build`
Expected: builds clean.

- [x] **Step 6: Commit**

```bash
git add web/src/App.svelte web/src/app.css web/src/locales/en.json web/src/locales/gu.json web/src/locales/hi.json
git commit -m "feat(web): responsive mobile shell — bottom tabs + /more page

Below 768px: sidebar hides, a fixed bottom tab bar (Home/Budget/More)
takes over. 'More' is a full page rendering the same grouped nav list
(NavList, Task 2) the desktop sidebar uses — same structure, just a
different container, so there's one source of truth for what's in
the nav."
```

---

### Task 4: Desktop sidebar quick actions

**Files:**
- Modify: `web/src/App.svelte`
- Modify: `web/src/app.css`

**Interfaces:**
- Consumes: the `addExpenseOpen`/`splitBillOpen`/`contributeOpen` setters already in scope from Task 1.

- [x] **Step 1: Add compact quick-action buttons above the sidebar's nav list**

In `web/src/App.svelte`, change:

```svelte
  <aside>
    <NavList {groups} {pages} currentRoute={$route} {iconFor} />
  </aside>
```

to:

```svelte
  <aside>
    <div class="sidebar-quick-actions">
      <button type="button" title={$t('home.quick_add_expense')} onclick={() => { addExpenseOpen = true }}>
        <ShoppingCart size={16} aria-hidden="true" />
      </button>
      <button type="button" title={$t('home.quick_split')} onclick={() => { splitBillOpen = true }}>
        <Receipt size={16} aria-hidden="true" />
      </button>
      <button type="button" title={$t('home.quick_contribute')} onclick={() => { contributeOpen = true }}>
        <HandCoins size={16} aria-hidden="true" />
      </button>
    </div>
    <NavList {groups} {pages} currentRoute={$route} {iconFor} />
  </aside>
```

Add `ShoppingCart, Receipt, HandCoins` to the existing lucide-svelte import line in `App.svelte`.

- [x] **Step 2: Style it, and hide it on mobile (bottom tabs cover this need there)**

In `web/src/app.css`, add:

```css
.sidebar-quick-actions {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 1rem;
}

.sidebar-quick-actions button {
  flex: 1;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 0.5rem;
  border: 1px solid var(--neutral-200, var(--pico-muted-border-color));
  border-radius: var(--radius-md, var(--pico-border-radius));
  background: var(--neutral-50, transparent);
  color: var(--neutral-500, var(--pico-color));
  cursor: pointer;
}

.sidebar-quick-actions button:hover {
  background: var(--neutral-200);
}

@media (max-width: 767px) {
  .sidebar-quick-actions {
    display: none;
  }
}
```

- [x] **Step 3: Build**

Run: `cd web && bun run build`
Expected: builds clean.

- [x] **Step 4: Commit**

```bash
git add web/src/App.svelte web/src/app.css
git commit -m "feat(web): desktop sidebar quick actions

Compact icon buttons pinned above the nav list, wired to the same
sheets Home's QuickActionGrid opens (Task 1's lifted state) — reachable
from any page now, not just Home. Hidden below 768px since the bottom
tab bar covers the same need there."
```

---

### Task 5: Full browser verification

- [x] **Step 1: Build and launch against seeded demo data**

```bash
cd /home/eelfire/ouch/dokfin
make web-build
cargo build
cargo run -- -D /tmp/dokfin-shell-check.db config seed-demo --force
cargo run -- -D /tmp/dokfin-shell-check.db serve --static-dir web/dist --port 5091
```

- [x] **Step 2: Verify mobile (480px width)**

Screenshot `#/`. Confirm: sidebar is gone, a bottom tab bar (Home/Budget/More) is visible and fixed to the bottom, Home's content (hero, quick actions, activity) is no longer cramped/truncated the way the original mobile screenshot was.

Click "More" — confirm it navigates to `/more` and shows the full grouped list (same groups as the desktop sidebar had).

Click "Budget" — confirm it navigates to `/budget`.

Tap "Add Expense" from Home's quick-action grid — confirm the sheet still opens and can be submitted (reuse the same driving pattern as the guided-flows plan's Task 8, just at this viewport).

- [x] **Step 3: Verify desktop (1280px width)**

Screenshot `#/`. Confirm: sidebar is present, bottom tabs are gone, three small icon buttons sit above the nav list.

Navigate to `#/chit` (a non-Home page). Click the sidebar's "Add Expense" icon button — confirm the sheet opens (this is the scenario Task 1's refactor exists for: the sheet must work even when Home isn't the mounted page). Fill it in and submit; confirm no console errors and the sheet closes.

- [x] **Step 4: Verify no console errors throughout, and check the refreshTick mechanism**

While on `/budget` (a `DomainPage`-driven list), use the sidebar's "Contribute" quick action to add a budget contribution, then confirm `/budget`'s own displayed data reflects the change without a manual reload — this proves the `refreshTick` + `{#key}` remount mechanism (Task 1) actually works for pages other than Home, not just Home.

- [x] **Step 5: Regression-check a couple of pages, stop the server**

Navigate to `#/insurance`, `#/holding` — confirm no console errors. Kill the `cargo run -- serve` process from Step 1.

- [x] **Step 6: Run the Rust suite**

Run: `cargo test`
Expected: all tests pass (no Rust changes in this plan).

---

## Self-Review

- **Spec coverage:** Covers the spec's responsive app-shell requirement in full (mobile bottom tabs + "More", desktop sidebar with pinned quick actions). Does not cover the Budget status page (`budget track` — Home's "View Budget" and the bottom tab's "Budget" both still point at the existing raw `/budget` list/create page) or the Tier 2 rollout (`DomainPage` → `ListRow`/`ChipPicker` for the other ~14 pages) — both remain a follow-up plan.
- **Placeholder scan:** No TBDs; every step has complete code, including the full replacement `<script>` block for `Home.svelte` rather than a partial diff (its shape changes enough — props instead of local state — that a partial diff would be ambiguous).
- **Type/interface consistency:** `Home.svelte`'s new props (`primaryBookId`, `onAddExpense`, `onSplitBill`, `onContribute`) match exactly what `App.svelte` passes in Task 1 Step 3. `NavList`'s props (`groups`, `pages`, `currentRoute`, `iconFor`) are used identically in both its `<aside>` call site (Task 2) and its `/more` page call site (Task 3) — same component, same contract, two places.
