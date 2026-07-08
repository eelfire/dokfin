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

  // ponytail: a small keyword map for the known default categories (Setup);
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

  <div class="field-label">{$t('expense.field.category')}</div>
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
    {$t('common.date')}
    <input type="date" bind:value={date} />
  </label>

  <label class="note-field">
    {$t('common.note')}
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
