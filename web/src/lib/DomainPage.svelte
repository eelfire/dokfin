<script>
  import { t } from './i18n'
  import { exec } from './api'
  import PageHeader from './PageHeader.svelte'
  import EntitySelect from './EntitySelect.svelte'
  import BookSelect from './BookSelect.svelte'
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

  let primaryCol = $derived(primaryColumn(columns))

  function flagFor(f) {
    return `--${f.arg ?? f.name.replace(/_/g, '-')}`
  }

  function cell(value) {
    if (value === null || value === undefined) return '—'
    const s = String(value)
    return s.length > 80 ? s.slice(0, 80) + '…' : s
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

  async function submit(event) {
    event.preventDefault()
    error = ''
    const args = [...config.createCommand]
    for (const f of config.fields) {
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
      form = blankForm()
      await refresh()
    } catch (e) {
      error = e.message
    }
  }

  $effect(() => {
    void config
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
            <label>
              {$t(f.labelKey)}
              <select bind:value={form[f.name]} required={f.required}>
                <option value="">—</option>
                {#each f.options as opt (opt)}
                  <option value={opt}>{opt}</option>
                {/each}
              </select>
            </label>
          {:else}
            <label>
              {$t(f.labelKey)}
              <input type={f.type ?? 'text'} bind:value={form[f.name]} required={f.required} placeholder={f.placeholder} />
            </label>
          {/if}
        {/each}
      </div>
      <button type="submit">{$t('action.add')}</button>
    </form>
  {/if}

  {#if config.listFilter}
    <form class="secondary-form" onsubmit={(e) => { e.preventDefault(); refresh() }}>
      <label>
        {$t(config.listFilter.labelKey)}
        <input type="text" bind:value={filterValue} required />
      </label>
      <button type="submit" class="outline secondary">{$t('action.load')}</button>
    </form>
  {/if}

  {#if error}<p class="error">{error}</p>{/if}
  {#if loading}<p>{$t('common.loading')}</p>{/if}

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
</section>
