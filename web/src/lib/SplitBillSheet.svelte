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
