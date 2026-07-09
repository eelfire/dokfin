<script>
  import { t } from './i18n'
  import { exec } from './api'
  import PageHeader from './PageHeader.svelte'
  import BookSelect from './BookSelect.svelte'
  import AccountSelect from './AccountSelect.svelte'
  import { FilePlus2 } from 'lucide-svelte'

  let bookId = $state('')
  let date = $state('')
  let narration = $state('')
  let lines = $state([
    { account_id: '', side: 'debit', amount: '', tds_section: '' },
    { account_id: '', side: 'credit', amount: '', tds_section: '' },
  ])
  let error = $state('')
  let message = $state('')
  let loading = $state(false)

  function addLine() {
    lines = [...lines, { account_id: '', side: 'debit', amount: '', tds_section: '' }]
  }

  function removeLine(i) {
    lines = lines.filter((_, idx) => idx !== i)
  }

  let debitTotal = $derived(lines.filter((l) => l.side === 'debit').reduce((s, l) => s + (Number(l.amount) || 0), 0))
  let creditTotal = $derived(lines.filter((l) => l.side === 'credit').reduce((s, l) => s + (Number(l.amount) || 0), 0))
  let balanced = $derived(Math.abs(debitTotal - creditTotal) < 0.01)

  async function submit(event) {
    event.preventDefault()
    error = ''
    message = ''

    const lineStrs = lines
      .filter((l) => l.account_id && l.amount)
      .map((l) => {
        const side = l.side === 'debit' ? 'd' : 'c'
        return l.tds_section ? `${l.account_id}:${side}:${l.amount}:${l.tds_section}` : `${l.account_id}:${side}:${l.amount}`
      })

    if (lineStrs.length < 2) {
      error = $t('error.min_two_lines')
      return
    }

    loading = true
    try {
      const result = await exec(['ledger', 'entry', 'create', '--book', bookId, '--date', date, '--narration', narration, '--lines', lineStrs.join(',')])
      message = result?.message ?? JSON.stringify(result)
      lines = [
        { account_id: '', side: 'debit', amount: '', tds_section: '' },
        { account_id: '', side: 'credit', amount: '', tds_section: '' },
      ]
      narration = ''
    } catch (e) {
      error = e.message
    } finally {
      loading = false
    }
  }
</script>

<section>
  <PageHeader icon={FilePlus2} titleKey="journal_entry.title" />

  <form onsubmit={submit}>
    <div class="field-row">
      <div class="field-block">
        <BookSelect bind:value={bookId} label={$t('journal_entry.field.book_id')} />
      </div>
      <label>
        {$t('journal_entry.field.date')}
        <input type="date" bind:value={date} required />
      </label>
      <label>
        {$t('journal_entry.field.narration')}
        <input type="text" bind:value={narration} required />
      </label>
    </div>

    <h3>{$t('journal_entry.lines')}</h3>
    {#each lines as line, i (i)}
      <div class="field-row">
        <div class="field-block">
          <AccountSelect bookId={bookId} bind:value={line.account_id} label={$t('journal_entry.field.account_id')} />
        </div>
        <label>
          {$t('journal_entry.field.side')}
          <select bind:value={line.side}>
            <option value="debit">{$t('journal_entry.debit')}</option>
            <option value="credit">{$t('journal_entry.credit')}</option>
          </select>
        </label>
        <label>
          {$t('journal_entry.field.amount')}
          <input type="number" step="0.01" bind:value={line.amount} required />
        </label>
        <label>
          {$t('journal_entry.field.tds_section')}
          <input type="text" bind:value={line.tds_section} />
        </label>
        <button type="button" class="outline secondary" onclick={() => removeLine(i)}>{$t('action.remove')}</button>
      </div>
    {/each}
    <button type="button" class="outline secondary" onclick={addLine}>{$t('journal_entry.add_line')}</button>

    <p class="balance-line" class:balanced class:unbalanced={!balanced}>
      {$t('journal_entry.debit_total')}: {debitTotal} — {$t('journal_entry.credit_total')}: {creditTotal}
      {balanced ? ` (${$t('journal_entry.balanced')})` : ` (${$t('journal_entry.unbalanced')})`}
    </p>

    <button type="submit">{$t('action.add')}</button>
  </form>

  {#if error}<p class="error">{error}</p>{/if}
  {#if message}<p class="success">{message}</p>{/if}
  {#if loading}<p>{$t('common.loading')}</p>{/if}
</section>
