<script>
  import { t, locale } from './i18n'
  import { exec } from './api'
  import { Wallet, TrendingUp, TrendingDown } from 'lucide-svelte'

  let report = $state(null)
  let allocation = $state({})
  let snapshots = $state([])
  let error = $state('')

  async function load() {
    try {
      const [nw, alloc, history] = await Promise.all([
        exec(['report', 'networth']),
        exec(['report', 'allocation']),
        exec(['snapshot', 'history', '--limit', '5']),
      ])
      report = nw
      allocation = alloc?.allocation ?? {}
      snapshots = Array.isArray(history) ? history : []
    } catch (e) {
      error = e.message
    }
  }

  const intlLocale = { en: 'en-IN', gu: 'gu-IN', hi: 'hi-IN' }

  function money(n) {
    return new Intl.NumberFormat(intlLocale[$locale] ?? 'en-IN', { style: 'currency', currency: 'INR', maximumFractionDigits: 0 }).format(n ?? 0)
  }

  load()
</script>

<section>
  <h2 class="page-header"><Wallet size={22} aria-hidden="true" /> {$t('home.title')}</h2>

  {#if error}
    <p class="error">{error}</p>
    <p><a href="#/setup">{$t('setup.title')}</a></p>
  {:else if report}
    <article class="hero-stat">
      <span class="stat-label">{$t('home.net_worth')}</span>
      <span class="stat-value">{money(report.net_worth)}</span>
    </article>

    <div class="grid">
      <article class="stat-card stat-positive">
        <TrendingUp size={20} aria-hidden="true" />
        <span class="stat-label">{$t('home.total_assets')}</span>
        <span class="stat-value-sm">{money(report.total_assets)}</span>
      </article>
      <article class="stat-card stat-negative">
        <TrendingDown size={20} aria-hidden="true" />
        <span class="stat-label">{$t('home.total_liabilities')}</span>
        <span class="stat-value-sm">{money(report.total_liabilities)}</span>
      </article>
    </div>

    {#if report.net_worth === 0}
      <p><a href="#/setup">{$t('setup.title')}</a></p>
    {/if}

    {#if Object.keys(allocation).length}
      <h3>{$t('home.allocation')}</h3>
      <ul class="allocation-list">
        {#each Object.entries(allocation) as [key, val] (key)}
          <li><span>{key.replace(/_/g, ' ')}</span> <span>{money(val.value)} ({val.percent}%)</span></li>
        {/each}
      </ul>
    {/if}

    {#if snapshots.length}
      <h3>{$t('home.snapshot_history')}</h3>
      <ul>
        {#each snapshots as s (s.id ?? s.taken_at)}
          <li>{s.date ?? s.taken_at}: {money(s.net_worth)} {#if s.growth_pct != null}({s.growth_pct}%){/if}</li>
        {/each}
      </ul>
    {/if}
  {:else}
    <p>{$t('common.loading')}</p>
  {/if}
</section>
