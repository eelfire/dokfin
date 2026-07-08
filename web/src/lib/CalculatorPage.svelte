<script>
  import { t } from './i18n'
  import { exec } from './api'
  import PageHeader from './PageHeader.svelte'

  let { config } = $props()

  let form = $state({})
  let result = $state(null)
  let error = $state('')
  let loading = $state(false)

  function flagFor(f) {
    return `--${f.arg ?? f.name.replace(/_/g, '-')}`
  }

  async function submit(event) {
    event.preventDefault()
    error = ''
    result = null

    const positionals = []
    const flags = []
    for (const f of config.fields) {
      const v = form[f.name]
      if (v === undefined || v === '' || v === null) {
        if (f.required) {
          error = $t('error.required')
          return
        }
        continue
      }
      if (f.positional) positionals.push(String(v))
      else flags.push(flagFor(f), String(v))
    }

    loading = true
    try {
      result = await exec([...config.command, ...positionals, ...flags])
    } catch (e) {
      error = e.message
    } finally {
      loading = false
    }
  }
</script>

<section>
  <PageHeader icon={config.icon} titleKey={config.titleKey} />

  <form onsubmit={submit}>
    <div class="field-row">
      {#each config.fields as f (f.name)}
        <label>
          {$t(f.labelKey)}
          {#if f.type === 'select'}
            <select bind:value={form[f.name]}>
              <option value="">—</option>
              {#each f.options as o (o)}
                <option value={o}>{o}</option>
              {/each}
            </select>
          {:else}
            <input type={f.type} bind:value={form[f.name]} required={f.required} placeholder={f.placeholder} />
          {/if}
        </label>
      {/each}
    </div>
    <button type="submit">{$t('action.calculate')}</button>
  </form>

  {#if error}<p class="error">{error}</p>{/if}
  {#if loading}<p>{$t('common.loading')}</p>{/if}

  {#if result}
    <pre class="result">{JSON.stringify(result, null, 2)}</pre>
  {/if}
</section>
