<script>
  import { t, locale } from './i18n'
  import { exec } from './api'
  import { money } from './format.js'
  import HeroStat from './HeroStat.svelte'
  import QuickActionGrid from './QuickActionGrid.svelte'
  import ListRow from './ListRow.svelte'
  import { ShoppingCart, Receipt, HandCoins, Wallet } from 'lucide-svelte'

  let { primaryBookId, onAddExpense, onSplitBill, onContribute } = $props()

  let report = $state(null)
  let allocation = $state({})
  let snapshots = $state([])
  let activity = $state([])
  let error = $state('')

  const actions = [
    { icon: ShoppingCart, iconBg: 'var(--accent-expense-bg)', iconColor: 'var(--accent-expense)', labelKey: 'home.quick_add_expense', onClick: () => onAddExpense() },
    { icon: Receipt, iconBg: 'var(--accent-split-bg)', iconColor: 'var(--accent-split)', labelKey: 'home.quick_split', onClick: () => onSplitBill() },
    { icon: HandCoins, iconBg: 'var(--accent-contribute-bg)', iconColor: 'var(--accent-contribute)', labelKey: 'home.quick_contribute', onClick: () => onContribute() },
    { icon: Wallet, iconBg: 'var(--accent-budget-bg)', iconColor: 'var(--accent-budget)', labelKey: 'home.quick_budget', href: '/budget-status' },
  ]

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

  $effect(() => {
    if (!primaryBookId) return
    exec(['ledger', 'entry', 'list', '--book', primaryBookId])
      .then((entries) => { activity = (Array.isArray(entries) ? entries : []).slice(0, 8) })
      .catch(() => { activity = [] })
  })

  load()
</script>

<section>
  <h2 class="page-header">{$t('home.title')}</h2>

  {#if error}
    <p class="error">{error}</p>
    <p><a href="#/setup">{$t('setup.title')}</a></p>
  {:else if report}
    <HeroStat
      label={$t('home.net_worth')}
      value={money(report.net_worth, $locale)}
      subs={[
        { label: $t('home.total_assets'), value: money(report.total_assets, $locale), tone: 'positive' },
        { label: $t('home.total_liabilities'), value: money(report.total_liabilities, $locale), tone: 'negative' },
      ]}
    />

    <QuickActionGrid {actions} />

    {#if report.net_worth === 0}
      <p><a href="#/setup">{$t('setup.title')}</a></p>
    {/if}

    <h3>{$t('home.recent_activity')}</h3>
    {#if activity.length}
      {#each activity as e (e.id)}
        <ListRow
          icon={ShoppingCart}
          iconBg="var(--accent-expense-bg)"
          iconColor="var(--accent-expense)"
          title={e.narration}
          subtitle={e.date}
          value={money(e.total_amount, $locale)}
        />
      {/each}
    {:else}
      <p class="muted">{$t('common.empty')}</p>
    {/if}

    {#if Object.keys(allocation).length}
      <h3>{$t('home.allocation')}</h3>
      {#each Object.entries(allocation) as [key, val] (key)}
        <ListRow
          icon={Wallet}
          iconBg="var(--accent-invest-bg)"
          iconColor="var(--accent-invest)"
          title={key.replace(/_/g, ' ')}
          value="{money(val.value, $locale)} ({val.percent}%)"
        />
      {/each}
    {/if}

    {#if snapshots.length}
      <h3>{$t('home.snapshot_history')}</h3>
      {#each snapshots as s (s.id ?? s.taken_at)}
        <ListRow
          icon={Wallet}
          iconBg="var(--neutral-50)"
          iconColor="var(--neutral-500)"
          title={money(s.net_worth, $locale)}
          subtitle={s.date ?? s.taken_at}
          value={s.growth_pct != null ? `${s.growth_pct}%` : ''}
          valueColor={s.growth_pct >= 0 ? 'var(--positive)' : 'var(--negative)'}
        />
      {/each}
    {/if}
  {:else}
    <p>{$t('common.loading')}</p>
  {/if}
</section>
