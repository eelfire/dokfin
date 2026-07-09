<script>
  import { t } from './i18n'
  import { exec } from './api'
  import PageHeader from './PageHeader.svelte'
  import EntitySelect from './EntitySelect.svelte'
  import BookSelect from './BookSelect.svelte'
  import ChipPicker from './ChipPicker.svelte'
  import ListRow from './ListRow.svelte'
  import { isMuted, primaryColumn } from './tableHeuristics.js'

  let { config } = $props()

  // ponytail: EntitySelect/BookSelect bind:value against a $bindable('') prop —
  // Svelte 5 rejects binding undefined into a bindable with a fallback, so every
  // field needs a defined starting value up front, not just the entity/book ones.
  function blankForm() {
    return Object.fromEntries((config.fields ?? []).map((f) => [f.name, '']))
  }

  let rows = $state([])
  let error = $state('')
  let loading = $state(false)
  let form = $state(blankForm())
  let filterValue = $state('')
  let columns = $state([])
  let editingId = $state(null)

  let primaryCol = $derived(primaryColumn(columns))

  function flagFor(f) {
    return `--${f.arg ?? f.name.replace(/_/g, '-')}`
  }

  function cell(value) {
    if (value === null || value === undefined) return '—'
    const s = String(value)
    return s.length > 80 ? s.slice(0, 80) + '…' : s
  }

  function rowSubtitle(row) {
    const sub = columns.find((c) => c !== primaryCol && isMuted(c))
    return sub ? cell(row[sub]) : ''
  }

  function rowValue(row) {
    const numCol = columns.find((c) => c !== primaryCol && typeof row[c] === 'number')
    return numCol !== undefined ? cell(row[numCol]) : ''
  }

  async function refresh() {
    if (!config.listCommand) {
      rows = []
      columns = []
      return
    }
    if (config.listFilter && !filterValue) {
      rows = []
      columns = []
      return
    }
    loading = true
    error = ''
    try {
      const args = [...config.listCommand]
      if (config.listFilter) args.push(flagFor(config.listFilter), filterValue)
      rows = await exec(args)
      columns = rows.length ? Object.keys(rows[0]) : []
    } catch (e) {
      error = e.message
    } finally {
      loading = false
    }
  }

  function startEdit(row) {
    editingId = row.id
    form = Object.fromEntries((config.fields ?? []).map((f) => [f.name, row[f.name] ?? '']))
  }

  function cancelEdit() {
    editingId = null
    form = blankForm()
  }

  async function submit(event) {
    event.preventDefault()
    error = ''
    const editing = editingId !== null
    const args = editing ? [...config.updateCommand, String(editingId)] : [...config.createCommand]
    for (const f of config.fields) {
      if (editing && (f.name === 'id' || f.editable === false)) continue
      const v = form[f.name]
      if (v === undefined || v === '' || v === null) {
        if (f.required) {
          error = $t('error.required')
          return
        }
        continue
      }
      if (f.name === 'members') {
        for (const part of String(v).split(',').map((s) => s.trim()).filter(Boolean)) {
          args.push('--member', part)
        }
        continue
      }
      args.push(flagFor(f), String(v))
    }
    try {
      await exec(args)
      cancelEdit()
      await refresh()
    } catch (e) {
      error = e.message
    }
  }

  async function remove() {
    if (editingId === null || !config.deleteCommand) return
    if (!confirm($t('confirm.delete_record'))) return
    error = ''
    try {
      await exec([...config.deleteCommand, String(editingId)])
      cancelEdit()
      await refresh()
    } catch (e) {
      error = e.message
    }
  }

  $effect(() => {
    void config
    void filterValue
    refresh()
  })
</script>

<section>
  <PageHeader icon={config.icon} titleKey={config.titleKey} />

  {#if config.fields?.length}
    <form onsubmit={submit}>
      <div class="field-row">
        {#each config.fields as f (f.name)}
          {#if f.type === 'entity'}
            <div class="field-block">
              <EntitySelect bind:value={form[f.name]} label={$t(f.labelKey)} />
            </div>
          {:else if f.type === 'book'}
            <div class="field-block">
              <BookSelect bind:value={form[f.name]} label={$t(f.labelKey)} />
            </div>
          {:else if f.type === 'select'}
            <div class="field-block">
              <div class="field-label">{$t(f.labelKey)}</div>
              <ChipPicker
                bind:value={form[f.name]}
                options={f.options.map((opt) => ({ id: opt, label: opt }))}
              />
            </div>
          {:else}
            <label>
              {$t(f.labelKey)}
              <input
                type={f.type ?? 'text'}
                bind:value={form[f.name]}
                required={f.required}
                placeholder={f.placeholder}
                disabled={editingId !== null && (f.name === 'id' || f.editable === false)}
              />
            </label>
          {/if}
        {/each}
      </div>
      <div class="field-row">
        <button type="submit">{editingId !== null ? $t('action.save') : $t('action.add')}</button>
        {#if editingId !== null}
          <button type="button" onclick={cancelEdit}>{$t('action.cancel')}</button>
          {#if config.deleteCommand}
            <button type="button" onclick={remove}>{$t('action.delete')}</button>
          {/if}
        {/if}
      </div>
    </form>
  {/if}

  {#if config.listFilter}
    <div class="field-block">
      <BookSelect bind:value={filterValue} label={$t(config.listFilter.labelKey)} />
    </div>
  {/if}

  {#if error}<p class="error">{error}</p>{/if}
  {#if loading}<p>{$t('common.loading')}</p>{/if}

  {#if rows.length}
    {#each rows as row, i (row.id ?? i)}
      <ListRow
        icon={config.icon}
        title={cell(row[primaryCol])}
        subtitle={rowSubtitle(row)}
        value={rowValue(row)}
        onclick={config.updateCommand ? () => startEdit(row) : null}
      />
    {/each}
  {:else if !loading}
    <p class="muted">{$t('common.empty')}</p>
  {/if}
</section>
