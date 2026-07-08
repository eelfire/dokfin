<script>
  import { t } from './i18n'
  import { exec } from './api'
  import PageHeader from './PageHeader.svelte'
  import { isMuted, primaryColumn } from './tableHeuristics.js'

  let { config } = $props()

  let idValue = $state('')
  let sectionRows = $state({})
  let error = $state('')
  let message = $state('')
  let loading = $state(false)

  function cell(value) {
    if (value === null || value === undefined) return '—'
    const s = String(value)
    return s.length > 80 ? s.slice(0, 80) + '…' : s
  }

  async function load() {
    if (!idValue) return
    error = ''
    loading = true
    try {
      const results = {}
      for (const s of config.sections) {
        results[s.titleKey] = await exec([...s.command, idValue])
      }
      sectionRows = results
    } catch (e) {
      error = e.message
    } finally {
      loading = false
    }
  }

  async function runAction() {
    if (!idValue) return
    error = ''
    try {
      const result = await exec([...config.action.command, idValue])
      await load()
      message = typeof result === 'object' && result?.message ? result.message : JSON.stringify(result)
    } catch (e) {
      error = e.message
    }
  }
</script>

<section>
  <PageHeader icon={config.icon} titleKey={config.titleKey} />

  <form onsubmit={(e) => { e.preventDefault(); message = ''; load() }}>
    <div class="field-row">
      <label>
        {$t(config.idLabelKey)}
        <input type="text" bind:value={idValue} required />
      </label>
    </div>
    <button type="submit">{$t('action.load')}</button>
    {#if config.action}
      <button type="button" class="contrast" onclick={runAction}>{$t(config.action.labelKey)}</button>
    {/if}
  </form>

  {#if error}<p class="error">{error}</p>{/if}
  {#if message}<p class="success">{message}</p>{/if}
  {#if loading}<p>{$t('common.loading')}</p>{/if}

  {#each config.sections as s (s.titleKey)}
    {@const rows = sectionRows[s.titleKey] ?? []}
    {@const cols = rows.length ? Object.keys(rows[0]) : []}
    {@const primaryCol = primaryColumn(cols)}
    {#if sectionRows[s.titleKey]}
      <h3>{$t(s.titleKey)}</h3>
      {#if rows.length}
        <div class="table-wrap">
          <table>
            <thead>
              <tr>{#each cols as c (c)}<th class:muted-col={isMuted(c)}>{c}</th>{/each}</tr>
            </thead>
            <tbody>
              {#each rows as row, i (i)}
                <tr>
                  {#each cols as c (c)}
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
      {:else}
        <p class="muted">{$t('common.empty')}</p>
      {/if}
    {/if}
  {/each}
</section>
