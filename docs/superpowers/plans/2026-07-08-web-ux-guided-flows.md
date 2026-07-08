# Web UX Redesign — Guided Add-Flows Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [x]`) syntax for tracking.

**Goal:** Replace Home's quick-action buttons (which currently just navigate to the existing raw forms) with three guided bottom-sheet flows — Add Expense, Split a Bill, Contribute — built from the design spec's amount-first, tap-not-type pattern. This is the change that actually fixes the original complaint: no more typing IDs or inventing your own slug for the things families do most often.

**Architecture:** Pure `web/` frontend work, building on the components from `docs/superpowers/plans/2026-07-08-web-ux-foundation.md` (`ListRow`, design tokens). No `/api/exec` contract changes — every flow assembles arguments for CLI commands that already exist, verified against `src/cli/*.rs` during planning. One small Setup extension (a few extra `ledger account create` calls) so a freshly onboarded family has categories to pick from.

**Tech Stack:** Svelte 5, native `<dialog>` element for the sheet/modal (handles backdrop, focus trap, and Escape-to-close for free — no hand-rolled overlay JS), existing `lucide-svelte` icons, existing `exec()`/`references.js` data layer.

## Global Constraints

- No new npm dependencies.
- Every guided flow's final "submit" step must build args for a command verified against the actual `src/cli/*.rs` signature — never guessed.
- Frontend changes verified in a real browser (build + `dokfin serve` + Playwright) — this project has no JS test framework and this plan doesn't add one.
- Reuse `ListRow`, design tokens, and `money()`/`format.js` from the foundation plan rather than duplicating.
- Never touch `~/.dokfin/dokfin.db` — verification uses a scratch `-D <path>` database.

---

### Task 1: `BottomSheet.svelte`

Uses the native `<dialog>` element: `showModal()` gives a backdrop, focus trap, and Escape-to-close with no custom JS. CSS alone makes it slide up from the bottom on narrow viewports and sit centered on wide ones.

**Files:**
- Create: `web/src/lib/BottomSheet.svelte`

**Interfaces:**
- Produces: `<BottomSheet bind:open={showSheet} title="Add Expense"> ...content... </BottomSheet>` — content is a named default slot (Svelte 5 `{@render children()}`), closes on backdrop click, Escape, or setting `open = false` from the parent.

- [x] **Step 1: Write the component**

```svelte
<!-- web/src/lib/BottomSheet.svelte -->
<script>
  import { X } from 'lucide-svelte'

  let { open = $bindable(false), title = '', children } = $props()
  let dialogEl

  $effect(() => {
    if (!dialogEl) return
    if (open && !dialogEl.open) dialogEl.showModal()
    if (!open && dialogEl.open) dialogEl.close()
  })

  function onClose() {
    open = false
  }
</script>

<dialog bind:this={dialogEl} onclose={onClose} onclick={(e) => { if (e.target === dialogEl) onClose() }}>
  <div class="sheet-header">
    <h3>{title}</h3>
    <button type="button" class="sheet-close" onclick={onClose} aria-label="Close">
      <X size={18} strokeWidth={2} aria-hidden="true" />
    </button>
  </div>
  <div class="sheet-body">
    {@render children?.()}
  </div>
</dialog>

<style>
  dialog {
    border: none;
    border-radius: var(--radius-lg) var(--radius-lg) 0 0;
    padding: var(--space-4);
    width: 100%;
    max-width: 420px;
    margin: auto 0 0;
    box-shadow: 0 -4px 24px rgba(0, 0, 0, 0.12);
  }
  dialog::backdrop {
    background: rgba(0, 0, 0, 0.4);
  }
  @media (min-width: 640px) {
    dialog {
      border-radius: var(--radius-lg);
      margin: auto;
    }
  }
  .sheet-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: var(--space-4);
  }
  .sheet-header h3 {
    margin: 0;
    font-size: 1rem;
  }
  .sheet-close {
    background: none;
    border: none;
    cursor: pointer;
    padding: var(--space-1);
    color: var(--neutral-500);
    display: flex;
  }
</style>
```

- [x] **Step 2: Build to verify it compiles**

Run: `cd web && bun run build`
Expected: builds clean. (Nothing renders `BottomSheet` yet — this only proves the component itself compiles.)

- [x] **Step 3: Commit**

```bash
git add web/src/lib/BottomSheet.svelte
git commit -m "feat(web): add BottomSheet component (native <dialog>-based)"
```

---

### Task 2: `AmountInput.svelte`

**Files:**
- Create: `web/src/lib/AmountInput.svelte`

**Interfaces:**
- Produces: `<AmountInput bind:value={amount} />` — `value` is a plain number (or empty string while the field is blank), matching what `$bindable` numeric inputs already do elsewhere in this codebase (e.g. `f.type === 'number'` fields in `DomainPage.svelte`).

- [x] **Step 1: Write the component**

```svelte
<!-- web/src/lib/AmountInput.svelte -->
<script>
  let { value = $bindable('') } = $props()
</script>

<div class="amount-input">
  <span class="amount-currency">₹</span>
  <input
    type="text"
    inputmode="decimal"
    autocomplete="off"
    placeholder="0"
    bind:value
    oninput={(e) => {
      // digits and at most one decimal point — no other client-side validation needed,
      // the backend rejects anything it can't parse as f64
      e.target.value = e.target.value.replace(/[^0-9.]/g, '')
      value = e.target.value
    }}
  />
</div>

<style>
  .amount-input {
    display: flex;
    align-items: baseline;
    justify-content: center;
    gap: 0.25rem;
    margin-bottom: var(--space-4);
  }
  .amount-currency {
    font-size: 1.3rem;
    color: var(--neutral-300);
  }
  input {
    font-size: 2.3rem;
    font-weight: 700;
    color: var(--neutral-900);
    border: none;
    outline: none;
    width: 100%;
    text-align: center;
    font-variant-numeric: tabular-nums;
    background: transparent;
  }
</style>
```

- [x] **Step 2: Commit**

```bash
git add web/src/lib/AmountInput.svelte
git commit -m "feat(web): add AmountInput component"
```

---

### Task 3: `ChipPicker.svelte`

Single-select (category, paid-by, pot) and multi-select (split among) from one component. Each option can render either an icon (category chips) or initials (people chips), matching the two visual styles validated during brainstorming.

**Files:**
- Create: `web/src/lib/ChipPicker.svelte`

**Interfaces:**
- Produces: `<ChipPicker options={[{id, label, icon?, initials?, iconBg, iconColor}]} bind:value={selected} multiple={false} />` — `value` is a string id in single mode, an array of ids in multi mode.

- [x] **Step 1: Write the component**

```svelte
<!-- web/src/lib/ChipPicker.svelte -->
<script>
  let { options, multiple = false, value = $bindable(multiple ? [] : '') } = $props()

  function isSelected(id) {
    return multiple ? value.includes(id) : value === id
  }

  function toggle(id) {
    if (multiple) {
      value = value.includes(id) ? value.filter((v) => v !== id) : [...value, id]
    } else {
      value = id
    }
  }
</script>

<div class="chip-row">
  {#each options as o (o.id)}
    <button type="button" class="chip" class:selected={isSelected(o.id)} onclick={() => toggle(o.id)}>
      <span class="chip-icon" style="background:{o.iconBg ?? 'var(--neutral-50)'}">
        {#if o.icon}
          {@const Icon = o.icon}
          <Icon size={18} strokeWidth={2} color={o.iconColor ?? 'var(--neutral-500)'} aria-hidden="true" />
        {:else}
          <span class="chip-initials" style="color:{o.iconColor ?? 'var(--neutral-500)'}">{o.initials ?? o.label?.[0] ?? '?'}</span>
        {/if}
      </span>
      <span class="chip-label">{o.label}</span>
    </button>
  {/each}
</div>

<style>
  .chip-row {
    display: flex;
    gap: var(--space-3);
    overflow-x: auto;
    padding-bottom: var(--space-1);
    margin-bottom: var(--space-3);
  }
  .chip {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-1);
    background: none;
    border: none;
    padding: 0;
    cursor: pointer;
    font: inherit;
    flex-shrink: 0;
  }
  .chip-icon {
    width: 44px;
    height: 44px;
    border-radius: 12px;
    display: flex;
    align-items: center;
    justify-content: center;
  }
  .chip.selected .chip-icon {
    outline: 2px solid var(--neutral-900);
    outline-offset: 2px;
  }
  .chip-initials {
    font-size: 0.85rem;
    font-weight: 700;
  }
  .chip-label {
    font-size: 0.66rem;
    color: var(--neutral-500);
    white-space: nowrap;
  }
</style>
```

- [x] **Step 2: Commit**

```bash
git add web/src/lib/ChipPicker.svelte
git commit -m "feat(web): add ChipPicker component (single + multi select)"
```

---

### Task 4: Setup creates default expense categories

Without this, a freshly onboarded family (not using the demo dataset) has only one generic "Expenses" account — the Add Expense sheet (Task 5) would have nothing but "Other" to pick from. Adds 4 child accounts under the existing generic Expenses account, using the schema's existing `parent_id` column.

**Files:**
- Modify: `web/src/lib/SetupPage.svelte:24-32`

**Interfaces:**
- Consumes: `ledger account create --id <id> --book <book> --name <name> --type expense --parent-id acct-expense` (existing command, `parent_id` verified present on `AccountCreateArgs` in `src/cli/ledger.rs`).

- [x] **Step 1: Extend the account-creation loop**

In `web/src/lib/SetupPage.svelte`, find:

```js
      for (const [acctId, acctName, acctType] of [
        ['acct-bank', 'Bank Savings', 'asset'],
        ['acct-cash', 'Cash', 'asset'],
        ['acct-income', 'Income', 'income'],
        ['acct-expense', 'Expenses', 'expense'],
      ]) {
        await exec(['ledger', 'account', 'create', '--id', acctId, '--book', bookId, '--name', acctName, '--type', acctType])
      }
```

Replace with:

```js
      for (const [acctId, acctName, acctType] of [
        ['acct-bank', 'Bank Savings', 'asset'],
        ['acct-cash', 'Cash', 'asset'],
        ['acct-income', 'Income', 'income'],
        ['acct-expense', 'Expenses', 'expense'],
      ]) {
        await exec(['ledger', 'account', 'create', '--id', acctId, '--book', bookId, '--name', acctName, '--type', acctType])
      }
      // Default expense categories, as children of the generic Expenses account,
      // so the Add Expense flow has something real to pick from on day one —
      // families can add more via the Ledger Accounts page later.
      for (const [acctId, acctName] of [
        ['acct-expense-grocery', 'Grocery'],
        ['acct-expense-utilities', 'Utilities'],
        ['acct-expense-medical', 'Medical'],
        ['acct-expense-other', 'Other'],
      ]) {
        await exec(['ledger', 'account', 'create', '--id', acctId, '--book', bookId, '--name', acctName, '--type', 'expense', '--parent-id', 'acct-expense'])
      }
```

- [x] **Step 2: Build and verify**

Run: `cd web && bun run build`
Expected: builds clean.

- [x] **Step 3: Commit**

```bash
git add web/src/lib/SetupPage.svelte
git commit -m "feat(web): Setup creates default expense categories

Without these, a freshly onboarded family has only the generic
'Expenses' account and nothing for the Add Expense flow's category
picker to show. Children of the existing Expenses account via the
schema's parent_id column — families can still add more later."
```

---

### Task 5: Add Expense sheet

**Files:**
- Create: `web/src/lib/AddExpenseSheet.svelte`
- Modify: `web/src/lib/Home.svelte` (wire the first quick action to open this sheet instead of navigating)

**Interfaces:**
- Consumes: `BottomSheet`, `AmountInput`, `ChipPicker` (Tasks 1-3); `loadAccounts(bookId)` from `references.js` (existing); `exec` from `api.js`.
- Produces: on submit, calls `ledger entry create --book <id> --date <date> --narration <note or category label> --lines "<expense_acct>:d:<amt>,<paid_by_acct>:c:<amt>"` — verified against `EntryCreateArgs`/`parse_entry_lines` in `src/cli/ledger.rs` (`account_id:d|c:amount` format, comma-delimited `--lines`).

- [x] **Step 1: Write the component**

```svelte
<!-- web/src/lib/AddExpenseSheet.svelte -->
<script>
  import { t } from './i18n'
  import { exec } from './api'
  import { loadAccounts } from './references.js'
  import BottomSheet from './BottomSheet.svelte'
  import AmountInput from './AmountInput.svelte'
  import ChipPicker from './ChipPicker.svelte'
  import { ShoppingCart, Zap, HeartPulse, Tag } from 'lucide-svelte'

  let { open = $bindable(false), bookId, onSaved } = $props()

  let amount = $state('')
  let category = $state('')
  let paidBy = $state('')
  let date = $state(new Date().toISOString().slice(0, 10))
  let note = $state('')
  let error = $state('')
  let saving = $state(false)

  let expenseAccounts = $state([])
  let assetAccounts = $state([])

  // ponytail: a small keyword map for the known default categories (Task 4);
  // any custom category a family adds later falls back to a generic tag icon
  // rather than trying to guess an icon from an arbitrary name.
  const categoryIcons = {
    grocery: ShoppingCart,
    utilities: Zap,
    medical: HeartPulse,
  }

  $effect(() => {
    if (!open || !bookId) return
    loadAccounts(bookId).then((accounts) => {
      expenseAccounts = accounts.filter((a) => a.type === 'expense' && a.parent_id)
      assetAccounts = accounts.filter((a) => a.type === 'asset')
    })
  })

  function reset() {
    amount = ''
    category = ''
    paidBy = ''
    date = new Date().toISOString().slice(0, 10)
    note = ''
    error = ''
  }

  async function save() {
    error = ''
    const amt = parseFloat(amount)
    if (!amt || amt <= 0) { error = $t('error.required'); return }
    if (!category || !paidBy) { error = $t('error.required'); return }

    saving = true
    try {
      const catAccount = expenseAccounts.find((a) => a.id === category)
      const narration = note || catAccount?.name || 'Expense'
      await exec([
        'ledger', 'entry', 'create',
        '--book', bookId,
        '--date', date,
        '--narration', narration,
        '--lines', `${category}:d:${amt},${paidBy}:c:${amt}`,
      ])
      reset()
      open = false
      onSaved?.()
    } catch (e) {
      error = e.message
    } finally {
      saving = false
    }
  }
</script>

<BottomSheet bind:open title={$t('home.quick_add_expense')}>
  <AmountInput bind:value={amount} />

  <div class="field-label">{$t('expense.field.category') ?? 'Category'}</div>
  <ChipPicker
    bind:value={category}
    options={expenseAccounts.map((a) => ({
      id: a.id,
      label: a.name,
      icon: categoryIcons[a.name.toLowerCase()] ?? Tag,
      iconBg: 'var(--accent-expense-bg)',
      iconColor: 'var(--accent-expense)',
    }))}
  />

  <div class="field-label">{$t('expense.field.paid_by')}</div>
  <ChipPicker
    bind:value={paidBy}
    options={assetAccounts.map((a) => ({
      id: a.id,
      label: a.name,
      initials: a.name?.[0] ?? '?',
      iconBg: 'var(--accent-ledger-bg)',
      iconColor: 'var(--accent-ledger)',
    }))}
  />

  <label class="date-field">
    {$t('common.date') ?? 'When'}
    <input type="date" bind:value={date} />
  </label>

  <label class="note-field">
    {$t('common.note') ?? 'Note'}
    <input type="text" bind:value={note} placeholder="e.g. weekly vegetables" />
  </label>

  {#if error}<p class="error">{error}</p>{/if}

  <button type="button" class="sheet-cta" disabled={saving} onclick={save}>
    {saving ? $t('common.loading') : $t('action.add')}
  </button>
</BottomSheet>

<style>
  .field-label {
    font-size: 0.68rem;
    color: var(--neutral-300);
    text-transform: uppercase;
    letter-spacing: 0.04em;
    margin-bottom: var(--space-2);
  }
  .date-field, .note-field {
    display: block;
    font-size: 0.75rem;
    color: var(--neutral-500);
    margin-bottom: var(--space-3);
  }
  .date-field input, .note-field input {
    display: block;
    margin-top: var(--space-1);
  }
  .sheet-cta {
    width: 100%;
    background: var(--neutral-900);
    color: #fff;
    border: none;
    border-radius: var(--radius-md);
    padding: var(--space-3);
    font-size: 0.85rem;
    font-weight: 700;
    cursor: pointer;
    margin-top: var(--space-2);
  }
  .sheet-cta:disabled {
    opacity: 0.6;
    cursor: default;
  }
</style>
```

- [x] **Step 2: Check the `expense.field.category`/`common.date`/`common.note` translation keys**

Run: `grep -n '"expense.field.category"\|"common.date"\|"common.note"\|"error.required"\|"action.add"' web/src/locales/en.json`

If `common.date`/`common.note` don't exist (the `??` fallback in the component covers this at runtime, but real translations are better than the English fallback leaking into gu/hi), add them to all three locale files next to the other `common.*` keys:

```json
  "common.date": "When",
  "common.note": "Note",
```

gu.json:
```json
  "common.date": "ક્યારે",
  "common.note": "નોંધ",
```

hi.json:
```json
  "common.date": "कब",
  "common.note": "टिप्पणी",
```

(`error.required` and `action.add` already exist — confirmed used by `DomainPage.svelte` today.)

- [x] **Step 3: Wire into Home's first quick action**

In `web/src/lib/Home.svelte`, this needs: (a) importing `AddExpenseSheet`, (b) tracking which book to operate on (reuse the same "book with the most activity" resolution from the foundation plan — store it in a variable instead of only using it inline), (c) local `open` state, (d) changing the first action's behavior from `href` navigation to opening the sheet.

Change the `<script>` block's top:

```js
  import AddExpenseSheet from './AddExpenseSheet.svelte'
```

Change `let activity = $state([])` to also track the resolved book id:

```js
  let activity = $state([])
  let primaryBookId = $state('')
  let addExpenseOpen = $state(false)
```

In `load()`, where `activity = best.slice(0, 8)` is set, also capture which book that came from — change the per-book activity block to:

```js
      if (Array.isArray(books) && books.length) {
        const perBook = await Promise.all(
          books.map((b) => exec(['ledger', 'entry', 'list', '--book', b.id]).catch(() => []))
        )
        let bestIdx = 0
        for (let i = 1; i < perBook.length; i++) {
          if ((perBook[i]?.length ?? 0) > (perBook[bestIdx]?.length ?? 0)) bestIdx = i
        }
        activity = (perBook[bestIdx] ?? []).slice(0, 8)
        primaryBookId = books[bestIdx].id
      }
```

Change the first action's definition from a navigating `href` to an `onClick`:

```js
  const actions = [
    { icon: ShoppingCart, iconBg: 'var(--accent-expense-bg)', iconColor: 'var(--accent-expense)', labelKey: 'home.quick_add_expense', onClick: () => { addExpenseOpen = true } },
    { icon: Receipt, iconBg: 'var(--accent-split-bg)', iconColor: 'var(--accent-split)', labelKey: 'home.quick_split', href: '/expense' },
    { icon: HandCoins, iconBg: 'var(--accent-contribute-bg)', iconColor: 'var(--accent-contribute)', labelKey: 'home.quick_contribute', href: '/budget-contribute' },
    { icon: Wallet, iconBg: 'var(--accent-budget-bg)', iconColor: 'var(--accent-budget)', labelKey: 'home.quick_budget', href: '/budget' },
  ]
```

Add the sheet to the markup, right after `<QuickActionGrid {actions} />`:

```svelte
    <AddExpenseSheet bind:open={addExpenseOpen} bookId={primaryBookId} onSaved={load} />
```

- [x] **Step 4: Update `QuickActionGrid` to support `onClick` alongside `href`**

In `web/src/lib/QuickActionGrid.svelte`, change:

```svelte
    <button type="button" class="quick-action" onclick={() => navigate(a.href)}>
```

to:

```svelte
    <button type="button" class="quick-action" onclick={() => a.onClick ? a.onClick() : navigate(a.href)}>
```

- [x] **Step 5: Build and manually verify**

Run: `cd web && bun run build`

Then follow Task 8's browser verification for this specific flow (don't do a separate ad hoc check here — Task 8 covers all three sheets together against seeded data).

- [x] **Step 6: Commit**

```bash
git add web/src/lib/AddExpenseSheet.svelte web/src/lib/Home.svelte web/src/lib/QuickActionGrid.svelte web/src/locales/en.json web/src/locales/gu.json web/src/locales/hi.json
git commit -m "feat(web): Add Expense guided flow

Amount-first bottom sheet: category and paid-by are ChipPickers over
the book's actual expense/asset accounts (fetched live, never typed),
date defaults to today, note is optional. Submits as a normal ledger
entry — same command the raw Journal Entry page already uses."
```

---

### Task 6: Split a Bill sheet

**Files:**
- Create: `web/src/lib/SplitBillSheet.svelte`
- Modify: `web/src/lib/Home.svelte` (second quick action)

**Interfaces:**
- Consumes: `exec(['family', 'list'])` (existing, returns `FamilyMember[]` with `.name`); `BottomSheet`, `AmountInput`, `ChipPicker`.
- Produces: `expense create --id <auto> --name <desc> --total <amt> --paid-by <name> --date <date> --member <name:share> [--member <name:share> ...]` — verified against `ExpenseCreateArgs` in `src/cli/expense.rs` (`--member` is `Vec<String>`, each parsed as `name:amount` by `models::expense_split::create`).

- [x] **Step 1: Write the component**

```svelte
<!-- web/src/lib/SplitBillSheet.svelte -->
<script>
  import { t } from './i18n'
  import { exec } from './api'
  import BottomSheet from './BottomSheet.svelte'
  import AmountInput from './AmountInput.svelte'
  import ChipPicker from './ChipPicker.svelte'

  let { open = $bindable(false), onSaved } = $props()

  let amount = $state('')
  let description = $state('')
  let paidBy = $state('')
  let splitAmong = $state([])
  let date = $state(new Date().toISOString().slice(0, 10))
  let error = $state('')
  let saving = $state(false)

  let members = $state([])

  $effect(() => {
    if (!open) return
    exec(['family', 'list']).then((rows) => { members = Array.isArray(rows) ? rows : [] })
  })

  function reset() {
    amount = ''
    description = ''
    paidBy = ''
    splitAmong = []
    date = new Date().toISOString().slice(0, 10)
    error = ''
  }

  // Splits `total` into `n` shares that sum exactly to `total`, rounded to paise —
  // the last share absorbs whatever the rounding of the others leaves over.
  function splitEqually(total, n) {
    const each = Math.floor((total / n) * 100) / 100
    const shares = Array(n).fill(each)
    const remainder = Math.round((total - each * n) * 100) / 100
    shares[n - 1] = Math.round((shares[n - 1] + remainder) * 100) / 100
    return shares
  }

  async function save() {
    error = ''
    const amt = parseFloat(amount)
    if (!amt || amt <= 0 || !description || !paidBy || splitAmong.length === 0) {
      error = $t('error.required')
      return
    }

    saving = true
    try {
      const shares = splitEqually(amt, splitAmong.length)
      const memberArgs = splitAmong.flatMap((name, i) => ['--member', `${name}:${shares[i]}`])
      await exec([
        'expense', 'create',
        '--id', `expense-${Date.now()}`,
        '--name', description,
        '--total', String(amt),
        '--paid-by', paidBy,
        '--date', date,
        ...memberArgs,
      ])
      reset()
      open = false
      onSaved?.()
    } catch (e) {
      error = e.message
    } finally {
      saving = false
    }
  }
</script>

<BottomSheet bind:open title={$t('home.quick_split')}>
  <AmountInput bind:value={amount} />

  <label class="text-field">
    {$t('expense.field.name')}
    <input type="text" bind:value={description} placeholder="e.g. Dinner at Rajwadu" />
  </label>

  <div class="field-label">{$t('expense.field.paid_by')}</div>
  <ChipPicker
    bind:value={paidBy}
    options={members.map((m) => ({ id: m.name, label: m.name, initials: m.name?.[0] ?? '?', iconBg: 'var(--accent-split-bg)', iconColor: 'var(--accent-split)' }))}
  />

  <div class="field-label">{$t('expense.field.members')}</div>
  <ChipPicker
    multiple
    bind:value={splitAmong}
    options={members.map((m) => ({ id: m.name, label: m.name, initials: m.name?.[0] ?? '?', iconBg: 'var(--accent-split-bg)', iconColor: 'var(--accent-split)' }))}
  />

  <label class="date-field">
    {$t('common.date')}
    <input type="date" bind:value={date} />
  </label>

  {#if error}<p class="error">{error}</p>{/if}

  <button type="button" class="sheet-cta" disabled={saving} onclick={save}>
    {saving ? $t('common.loading') : $t('action.add')}
  </button>
</BottomSheet>

<style>
  .field-label {
    font-size: 0.68rem;
    color: var(--neutral-300);
    text-transform: uppercase;
    letter-spacing: 0.04em;
    margin-bottom: var(--space-2);
  }
  .text-field, .date-field {
    display: block;
    font-size: 0.75rem;
    color: var(--neutral-500);
    margin-bottom: var(--space-3);
  }
  .text-field input, .date-field input {
    display: block;
    margin-top: var(--space-1);
  }
  .sheet-cta {
    width: 100%;
    background: var(--neutral-900);
    color: #fff;
    border: none;
    border-radius: var(--radius-md);
    padding: var(--space-3);
    font-size: 0.85rem;
    font-weight: 700;
    cursor: pointer;
    margin-top: var(--space-2);
  }
  .sheet-cta:disabled {
    opacity: 0.6;
    cursor: default;
  }
</style>
```

- [x] **Step 2: Wire into Home's second quick action**

In `web/src/lib/Home.svelte`:

```js
  import SplitBillSheet from './SplitBillSheet.svelte'
```

```js
  let splitBillOpen = $state(false)
```

Change the second action:

```js
    { icon: Receipt, iconBg: 'var(--accent-split-bg)', iconColor: 'var(--accent-split)', labelKey: 'home.quick_split', onClick: () => { splitBillOpen = true } },
```

Add to markup:

```svelte
    <SplitBillSheet bind:open={splitBillOpen} onSaved={load} />
```

- [x] **Step 3: Build**

Run: `cd web && bun run build`
Expected: builds clean.

- [x] **Step 4: Commit**

```bash
git add web/src/lib/SplitBillSheet.svelte web/src/lib/Home.svelte
git commit -m "feat(web): Split a Bill guided flow

Paid-by and split-among are ChipPickers over family members (existing
'family list', matching what expense_split already stores — plain
names, not entity IDs). Equal split computed client-side and rounded
so shares sum exactly to the total. ID is generated (expense-<ts>),
never typed by the user."
```

---

### Task 7: Contribute sheet

Scoped to budget pots only, per the spec's correction — chit funds don't have a "record this installment" command today.

**Files:**
- Create: `web/src/lib/ContributeSheet.svelte`
- Modify: `web/src/lib/Home.svelte` (third quick action)

**Interfaces:**
- Consumes: `exec(['budget', 'list'])` (existing, `BudgetSummary[]`); `exec(['family', 'list'])` for the contributor picker.
- Produces: `budget contribute --budget-id <id> --contributor <name> --amount <amt>` — verified against `BudgetContributeArgs` in `src/cli/budget.rs`.

- [x] **Step 1: Write the component**

```svelte
<!-- web/src/lib/ContributeSheet.svelte -->
<script>
  import { t } from './i18n'
  import { exec } from './api'
  import BottomSheet from './BottomSheet.svelte'
  import AmountInput from './AmountInput.svelte'
  import ChipPicker from './ChipPicker.svelte'
  import { Wallet } from 'lucide-svelte'

  let { open = $bindable(false), onSaved } = $props()

  let amount = $state('')
  let budgetId = $state('')
  let contributor = $state('')
  let error = $state('')
  let saving = $state(false)

  let budgets = $state([])
  let members = $state([])

  $effect(() => {
    if (!open) return
    exec(['budget', 'list']).then((rows) => { budgets = Array.isArray(rows) ? rows : [] })
    exec(['family', 'list']).then((rows) => { members = Array.isArray(rows) ? rows : [] })
  })

  function reset() {
    amount = ''
    budgetId = ''
    contributor = ''
    error = ''
  }

  async function save() {
    error = ''
    const amt = parseFloat(amount)
    if (!amt || amt <= 0 || !budgetId || !contributor) {
      error = $t('error.required')
      return
    }

    saving = true
    try {
      await exec(['budget', 'contribute', '--budget-id', budgetId, '--contributor', contributor, '--amount', String(amt)])
      reset()
      open = false
      onSaved?.()
    } catch (e) {
      error = e.message
    } finally {
      saving = false
    }
  }
</script>

<BottomSheet bind:open title={$t('home.quick_contribute')}>
  <AmountInput bind:value={amount} />

  <div class="field-label">{$t('nav.budget')}</div>
  <ChipPicker
    bind:value={budgetId}
    options={budgets.map((b) => ({ id: b.id, label: b.name, icon: Wallet, iconBg: 'var(--accent-contribute-bg)', iconColor: 'var(--accent-contribute)' }))}
  />

  <div class="field-label">{$t('budget_contribute.field.contributor')}</div>
  <ChipPicker
    bind:value={contributor}
    options={members.map((m) => ({ id: m.name, label: m.name, initials: m.name?.[0] ?? '?', iconBg: 'var(--accent-contribute-bg)', iconColor: 'var(--accent-contribute)' }))}
  />

  {#if error}<p class="error">{error}</p>{/if}

  <button type="button" class="sheet-cta" disabled={saving} onclick={save}>
    {saving ? $t('common.loading') : $t('action.add')}
  </button>
</BottomSheet>

<style>
  .field-label {
    font-size: 0.68rem;
    color: var(--neutral-300);
    text-transform: uppercase;
    letter-spacing: 0.04em;
    margin-bottom: var(--space-2);
  }
  .sheet-cta {
    width: 100%;
    background: var(--neutral-900);
    color: #fff;
    border: none;
    border-radius: var(--radius-md);
    padding: var(--space-3);
    font-size: 0.85rem;
    font-weight: 700;
    cursor: pointer;
    margin-top: var(--space-2);
  }
  .sheet-cta:disabled {
    opacity: 0.6;
    cursor: default;
  }
</style>
```

Check `budget_contribute.field.contributor` exists: `grep -n '"budget_contribute.field.contributor"' web/src/locales/en.json` (it's used by `budget-contribute.js`'s existing config, so it should already be present — if not, add `"budget_contribute.field.contributor": "Contributor"` and gu/hi equivalents next to the other `budget_contribute.field.*` keys).

- [x] **Step 2: Wire into Home's third quick action**

In `web/src/lib/Home.svelte`:

```js
  import ContributeSheet from './ContributeSheet.svelte'
```

```js
  let contributeOpen = $state(false)
```

Change the third action:

```js
    { icon: HandCoins, iconBg: 'var(--accent-contribute-bg)', iconColor: 'var(--accent-contribute)', labelKey: 'home.quick_contribute', onClick: () => { contributeOpen = true } },
```

Add to markup:

```svelte
    <ContributeSheet bind:open={contributeOpen} onSaved={load} />
```

- [x] **Step 3: Build**

Run: `cd web && bun run build`
Expected: builds clean.

- [x] **Step 4: Commit**

```bash
git add web/src/lib/ContributeSheet.svelte web/src/lib/Home.svelte
git commit -m "feat(web): Contribute guided flow (budget pots)

Which-pot and contributor are ChipPickers over 'budget list' and
'family list'. Scoped to budgets only per the spec correction — chit
funds have no per-month payment command today."
```

---

### Task 8: Full browser verification

- [x] **Step 1: Build and launch against seeded demo data**

```bash
cd /home/eelfire/ouch/dokfin
make web-build
cargo build
cargo run -- -D /tmp/dokfin-flows-check.db config seed-demo --force
cargo run -- -D /tmp/dokfin-flows-check.db serve --static-dir web/dist --port 5096
```

- [x] **Step 2: Drive each of the three flows end-to-end with Playwright and cross-check the result via the API**

For each flow: open Home, click the quick action, verify the sheet opens (native `<dialog>` — check `page.locator('dialog[open]')` is visible), fill in the fields (amount via `fill`, chips via `click` on `.chip` elements matching the option's label), submit, verify the sheet closes and Home's activity/data reflects the new record. Then confirm via a direct API call that matches Task 5/6/7's documented command:

```bash
# after driving Add Expense in the browser for e.g. a ₹500 "Medical" expense paid from Bank:
curl -s -X POST http://localhost:5096/api/exec -H 'content-type: application/json' \
  -d '{"args":["ledger","entry","list","--book","book-family"]}' | head -c 400
# should show the new entry with the right narration/amount

# after driving Split a Bill:
curl -s -X POST http://localhost:5096/api/exec -H 'content-type: application/json' \
  -d '{"args":["expense","list"]}' | head -c 400

# after driving Contribute:
curl -s -X POST http://localhost:5096/api/exec -H 'content-type: application/json' \
  -d '{"args":["budget","contributions","<budget-id-used>"]}' | head -c 400
```

- [x] **Step 3: Verify no console errors across the three flows**

Use `page.on('pageerror')`/`page.on('console')` per this session's established pattern; confirm empty on all three sheet interactions.

- [x] **Step 4: Verify the empty-database case doesn't crash**

```bash
cargo run -- -D /tmp/dokfin-flows-check-empty.db config init --force
cargo run -- -D /tmp/dokfin-flows-check-empty.db serve --static-dir web/dist --port 5095
```

Run Setup (Task 4's extended flow) against this empty DB, confirm the 4 default expense categories get created (`curl ... ledger account list --book <the-new-book-id>` shows `acct-expense-grocery` etc.), then open the Add Expense sheet and confirm the category chips show those 4 categories.

- [x] **Step 5: Regression-check a couple of untouched pages, then stop both servers**

Navigate to `#/chit` and `#/insurance`, confirm no console errors. Kill both `cargo run -- serve` processes from Steps 1 and 4.

- [x] **Step 6: Run the Rust suite once more**

Run: `cargo test`
Expected: all tests pass (no Rust changes in this plan, so this should be unaffected — but confirming nothing else broke is cheap).

---

## Self-Review

- **Spec coverage:** Covers the spec's 3 of 4 pilot flows that involve a form (Add Expense, Split a Bill, Contribute); "Check Budget" was already covered by the foundation plan's Home rebuild (no separate form needed for that one). Does not cover the Budget status page (`budget track`) or the responsive nav/shell restructure — those remain a follow-up plan, since this plan is already substantial and both of those are independent of the guided flows working.
- **Placeholder scan:** No TBDs; every component has complete code. Task 5 Step 2's locale-key check is conditional ("if they don't exist") but gives the exact keys/values to add either way, not a vague "add appropriate translations."
- **Type/interface consistency:** `ChipPicker`'s `options`/`value`/`multiple` props match across all three sheet components. `QuickActionGrid`'s `onClick`-or-`href` change (Task 5 Step 4) is applied once and used consistently by all three sheets' wiring into `Home.svelte`. Every backend command referenced (`ledger entry create`, `expense create`, `budget contribute`) was checked against its actual `src/cli/*.rs` `Args` struct during planning, not assumed.
