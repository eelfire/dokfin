# Web First Hour Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Let Kokila complete family setup and see a useful dashboard without typing UUIDs — setup wizard, entity/book/account pickers, and a richer home page (allocation + snapshot delta).

**Architecture:** Pure frontend changes in `web/` calling existing CLI via `exec()`. Shared `references.js` caches list commands. `EntitySelect.svelte` / `BookSelect.svelte` replace raw text fields in configs and journal entry. Setup wizard chains `entity create` → `family member create` → `ledger book create` → four default accounts. Home loads three parallel exec calls.

**Tech Stack:** Svelte 5, Vite, Bun, existing `/api/exec` endpoint.

**Prerequisite:** `2026-07-03-missing-schema-tables.md` (optional for this plan, but recommended before household features).

---

### File structure

| File | Responsibility |
|------|----------------|
| `web/src/lib/references.js` | Cached loaders: entities, books, accounts |
| `web/src/lib/EntitySelect.svelte` | Dropdown bound to entity id |
| `web/src/lib/BookSelect.svelte` | Dropdown bound to book id |
| `web/src/lib/AccountSelect.svelte` | Dropdown filtered by book |
| `web/src/lib/SetupPage.svelte` | First-run wizard |
| `web/src/lib/Home.svelte` | Enhanced dashboard |
| `web/src/App.svelte` | Register `/setup` route, empty-state link |
| `web/src/lib/configs/*.js` | Swap `type: 'text'` entity/book fields to `type: 'entity'` / `'book'` |
| `web/src/lib/DomainPage.svelte` | Render custom field types |
| `web/src/lib/JournalEntryPage.svelte` | Use BookSelect + AccountSelect |
| `web/src/locales/{en,gu,hi}.json` | Setup + home strings |

---

### Task 1: Reference loaders

**Files:**
- Create: `web/src/lib/references.js`

- [ ] **Step 1: Create references.js**

```javascript
import { exec } from './api.js'

let entityCache = null
let bookCache = null
const accountCache = new Map()

export async function loadEntities() {
  if (!entityCache) entityCache = await exec(['entity', 'list'])
  return entityCache
}

export async function loadBooks() {
  if (!bookCache) bookCache = await exec(['ledger', 'book', 'list'])
  return bookCache
}

export async function loadAccounts(bookId) {
  if (!bookId) return []
  if (!accountCache.has(bookId)) {
    const rows = await exec(['ledger', 'account', 'list', bookId])
    accountCache.set(bookId, rows)
  }
  return accountCache.get(bookId)
}

export function clearReferenceCache() {
  entityCache = null
  bookCache = null
  accountCache.clear()
}
```

- [ ] **Step 2: Commit**

```bash
git add web/src/lib/references.js
git commit -m "feat(web): add reference loaders for entity/book/account pickers"
```

---

### Task 2: EntitySelect component

**Files:**
- Create: `web/src/lib/EntitySelect.svelte`

- [ ] **Step 1: Create EntitySelect.svelte**

```svelte
<script>
  import { onMount } from 'svelte'
  import { loadEntities } from './references.js'

  let { value = $bindable(''), required = false, label = 'Entity' } = $props()

  let options = $state([])

  onMount(async () => {
    const rows = await loadEntities()
    options = rows.map((r) => ({ id: r.id, label: r.name ?? r.id }))
  })
</script>

<label>
  {label}
  <select bind:value {required}>
    <option value="">—</option>
    {#each options as o (o.id)}
      <option value={o.id}>{o.label}</option>
    {/each}
  </select>
</label>
```

- [ ] **Step 2: Commit**

```bash
git add web/src/lib/EntitySelect.svelte
git commit -m "feat(web): add EntitySelect dropdown component"
```

---

### Task 3: BookSelect and AccountSelect components

**Files:**
- Create: `web/src/lib/BookSelect.svelte`
- Create: `web/src/lib/AccountSelect.svelte`

- [ ] **Step 1: Create BookSelect.svelte**

```svelte
<script>
  import { onMount } from 'svelte'
  import { loadBooks } from './references.js'

  let { value = $bindable(''), required = false, label = 'Book' } = $props()
  let options = $state([])

  onMount(async () => {
    const rows = await loadBooks()
    options = rows.map((r) => ({ id: r.id, label: r.name ?? r.id }))
  })
</script>

<label>
  {label}
  <select bind:value {required}>
    <option value="">—</option>
    {#each options as o (o.id)}
      <option value={o.id}>{o.label}</option>
    {/each}
  </select>
</label>
```

- [ ] **Step 2: Create AccountSelect.svelte**

```svelte
<script>
  import { loadAccounts } from './references.js'

  let { bookId = '', value = $bindable(''), required = false, label = 'Account' } = $props()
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

<label>
  {label}
  <select bind:value {required} disabled={!bookId}>
    <option value="">—</option>
    {#each options as o (o.id)}
      <option value={o.id}>{o.label}</option>
    {/each}
  </select>
</label>
```

- [ ] **Step 3: Commit**

```bash
git add web/src/lib/BookSelect.svelte web/src/lib/AccountSelect.svelte
git commit -m "feat(web): add BookSelect and AccountSelect components"
```

---

### Task 4: DomainPage custom field types

**Files:**
- Modify: `web/src/lib/DomainPage.svelte`

- [ ] **Step 1: Import select components and render by field type**

At top of script:

```javascript
  import EntitySelect from './EntitySelect.svelte'
  import BookSelect from './BookSelect.svelte'
```

In the form `{#each config.fields as f}` block, replace the single `<input>` with:

```svelte
      {#if f.type === 'entity'}
        <EntitySelect bind:value={form[f.name]} required={f.required} label={$t(f.labelKey)} />
      {:else if f.type === 'book'}
        <BookSelect bind:value={form[f.name]} required={f.required} label={$t(f.labelKey)} />
      {:else if f.type === 'select'}
        <label>
          {$t(f.labelKey)}
          <select bind:value={form[f.name]} required={f.required}>
            {#each f.options as opt}
              <option value={opt}>{opt}</option>
            {/each}
          </select>
        </label>
      {:else}
        <label>
          {$t(f.labelKey)}
          <input type={f.type ?? 'text'} bind:value={form[f.name]} required={f.required} />
        </label>
      {/if}
```

- [ ] **Step 2: Update configs to use picker types**

In `web/src/lib/configs/budget.js`, change entity field:

```javascript
    { name: 'entity_id', labelKey: 'budget.field.entity_id', type: 'entity' },
```

In `web/src/lib/configs/holding.js`, change entity field similarly.

In `web/src/lib/configs/goal.js`, change entity field similarly.

In `web/src/lib/configs/ledger-account.js`, change book filter field:

```javascript
    { name: 'book_id', labelKey: 'ledger_account.field.book_id', type: 'book', required: true },
```

- [ ] **Step 3: Manual test**

Run: `make serve-api` in one terminal, `make dev` in another.
Open `http://localhost:5173/#/budget` — entity field should be dropdown after creating entities.

- [ ] **Step 4: Commit**

```bash
git add web/src/lib/DomainPage.svelte web/src/lib/configs/
git commit -m "feat(web): entity/book pickers in DomainPage forms"
```

---

### Task 5: Journal entry pickers

**Files:**
- Modify: `web/src/lib/JournalEntryPage.svelte`

- [ ] **Step 1: Replace book_id text input**

Import components:

```javascript
  import BookSelect from './BookSelect.svelte'
  import AccountSelect from './AccountSelect.svelte'
```

Replace book input:

```svelte
      <BookSelect bind:value={bookId} required label={$t('journal_entry.field.book_id')} />
```

Replace each line's account_id input:

```svelte
        <AccountSelect bookId={bookId} bind:value={line.account_id} required label={$t('journal_entry.field.account_id')} />
```

- [ ] **Step 2: Commit**

```bash
git add web/src/lib/JournalEntryPage.svelte
git commit -m "feat(web): book/account pickers on journal entry page"
```

---

### Task 6: Setup wizard page

**Files:**
- Create: `web/src/lib/SetupPage.svelte`
- Modify: `web/src/App.svelte`
- Modify: `web/src/locales/en.json`, `gu.json`, `hi.json`

- [ ] **Step 1: Create SetupPage.svelte**

```svelte
<script>
  import { t } from './i18n'
  import { exec } from './api'
  import { clearReferenceCache } from './references.js'
  import { navigate } from './router.js'
  import PageHeader from './PageHeader.svelte'
  import { Sparkles } from 'lucide-svelte'

  let familyName = $state('')
  let yourName = $state('')
  let error = $state('')
  let loading = $state(false)

  function slug(s) {
    return s.trim().toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '')
  }

  async function runSetup(event) {
    event.preventDefault()
    error = ''
    loading = true
    try {
      const entityId = `entity-${slug(yourName)}`
      const bookId = `book-${slug(familyName)}`
      await exec(['entity', 'create', '--id', entityId, '--name', yourName, '--type', 'individual'])
      await exec(['family', 'create', '--id', `member-${slug(yourName)}`, '--name', yourName, '--relation', 'self', '--entity-id', entityId])
      await exec(['ledger', 'book', 'create', '--id', bookId, '--name', familyName, '--entity-id', entityId])
      for (const [acctId, acctName, acctType] of [
        ['acct-bank', 'Bank Savings', 'asset'],
        ['acct-cash', 'Cash', 'asset'],
        ['acct-income', 'Income', 'income'],
        ['acct-expense', 'Expenses', 'expense'],
      ]) {
        await exec(['ledger', 'account', 'create', bookId, acctId, '--name', acctName, '--type', acctType])
      }
      clearReferenceCache()
      localStorage.setItem('dokfin-setup-done', '1')
      navigate('/')
    } catch (e) {
      error = e.message
    } finally {
      loading = false
    }
  }
</script>

<section>
  <PageHeader icon={Sparkles} titleKey="setup.title" />
  <p>{$t('setup.intro')}</p>
  {#if error}<p class="error">{error}</p>{/if}
  <form onsubmit={runSetup}>
    <label>{$t('setup.your_name')}<input bind:value={yourName} required /></label>
    <label>{$t('setup.family_name')}<input bind:value={familyName} required /></label>
    <button type="submit" disabled={loading}>{loading ? $t('common.loading') : $t('setup.submit')}</button>
  </form>
  <p><a href="#/" onclick={() => navigate('/')}>{$t('setup.skip')}</a></p>
</section>
```

- [ ] **Step 2: Register route in App.svelte**

Import SetupPage. Add to `pages`:

```javascript
    '/setup': { setup: true, navKey: 'nav.setup' },
```

In main content area, add branch before other routes:

```svelte
    {:else if current.setup}
      <SetupPage />
```

Add to `groups` admin section: `'/setup'`.

Add locale keys in `en.json`:

```json
  "nav.setup": "Setup",
  "setup.title": "Welcome to DokFin",
  "setup.intro": "Create your family book in under a minute.",
  "setup.your_name": "Your name",
  "setup.family_name": "Family / household name",
  "setup.submit": "Create my books",
  "setup.skip": "Skip for now"
```

Mirror keys in `gu.json` and `hi.json` (Gujarati/Hindi translations).

- [ ] **Step 3: Empty-state redirect on Home**

In `Home.svelte`, after load error or zero net worth on empty entity list, show link:

```svelte
    <p><a href="#/setup">{$t('setup.title')}</a></p>
```

- [ ] **Step 4: Commit**

```bash
git add web/src/lib/SetupPage.svelte web/src/App.svelte web/src/lib/Home.svelte web/src/locales/
git commit -m "feat(web): first-run setup wizard"
```

---

### Task 7: Enhanced home dashboard

**Files:**
- Modify: `web/src/lib/Home.svelte`
- Modify: `web/src/locales/en.json` (and gu, hi)

- [ ] **Step 1: Load allocation and snapshot history**

Replace `load()` in Home.svelte:

```javascript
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

  let allocation = $state({})
  let snapshots = $state([])
```

- [ ] **Step 2: Render allocation breakdown**

After the assets/liabilities grid:

```svelte
    {#if Object.keys(allocation).length}
      <h3>{$t('home.allocation')}</h3>
      <ul class="allocation-list">
        {#each Object.entries(allocation) as [key, val]}
          <li><span>{key.replace(/_/g, ' ')}</span> <span>{money(val.value)} ({val.percent}%)</span></li>
        {/each}
      </ul>
    {/if}

    {#if snapshots.length}
      <h3>{$t('home.snapshot_history')}</h3>
      <ul>
        {#each snapshots as s}
          <li>{s.date ?? s.taken_at}: {money(s.net_worth)} {#if s.growth_pct != null}({s.growth_pct}%){/if}</li>
        {/each}
      </ul>
    {/if}
```

Add locale keys: `home.allocation`, `home.snapshot_history`.

- [ ] **Step 3: Manual test with demo DB**

Run: `cargo run -- -D /tmp/demo.db config seed-demo --force` then serve with that DB.
Expected: home shows non-zero net worth, allocation rows, snapshot history if demo has snapshots.

- [ ] **Step 4: Commit**

```bash
git add web/src/lib/Home.svelte web/src/locales/
git commit -m "feat(web): home dashboard with allocation and snapshot history"
```

---

### Task 8: Verification

- [ ] **Step 1: Build frontend**

Run: `cd web && bun run build`
Expected: SUCCESS

- [ ] **Step 2: Run Rust tests (unchanged)**

Run: `cargo test`
Expected: all PASS

- [ ] **Step 3: Commit fixups**

```bash
git add -A
git commit -m "chore: web first-hour fixups"
```
