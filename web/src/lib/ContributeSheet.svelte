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
