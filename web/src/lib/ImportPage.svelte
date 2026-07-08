<script>
  import { t } from './i18n'
  import PageHeader from './PageHeader.svelte'

  let { config } = $props()

  let form = $state({})
  let file = $state(null)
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

    if (!file) {
      error = $t('error.required')
      return
    }

    const args = [...config.command]
    for (const f of config.fields ?? []) {
      const v = form[f.name]
      if (v === undefined || v === '') {
        if (f.required) {
          error = $t('error.required')
          return
        }
        continue
      }
      args.push(flagFor(f), String(v))
    }

    const body = new FormData()
    body.append('args', JSON.stringify(args))
    body.append('file', file)

    loading = true
    try {
      const res = await fetch('/api/upload', { method: 'POST', body })
      const text = await res.text()
      const data = text ? JSON.parse(text) : null
      if (!res.ok) throw new Error(data?.error ?? `Request failed (${res.status})`)
      result = data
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
      {#each config.fields ?? [] as f (f.name)}
        <label>
          {$t(f.labelKey)}
          <input type={f.type} bind:value={form[f.name]} required={f.required} />
        </label>
      {/each}
      <label>
        {$t('import.file')}
        <input type="file" accept=".csv" onchange={(e) => (file = e.target.files[0])} required />
      </label>
    </div>
    <button type="submit">{$t('action.import')}</button>
  </form>

  {#if error}<p class="error">{error}</p>{/if}
  {#if loading}<p>{$t('common.loading')}</p>{/if}
  {#if result}<pre class="result">{JSON.stringify(result, null, 2)}</pre>{/if}
</section>
