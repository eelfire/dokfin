<script>
  import { t, locale } from './i18n'
  import { exec } from './api'
  import { money } from './format.js'
  import PageHeader from './PageHeader.svelte'
  import HeroStat from './HeroStat.svelte'
  import ChipPicker from './ChipPicker.svelte'
  import ListRow from './ListRow.svelte'
  import { PieChart, Tag } from 'lucide-svelte'

  let budgets = $state([])
  let selectedBudget = $state('')
  let categories = $state([])
  let error = $state('')
  let loading = $state(false)

  async function loadBudgets() {
    budgets = await exec(['budget', 'list']).catch(() => [])
    if (budgets.length && !selectedBudget) selectedBudget = budgets[0].id
  }

  async function loadTrack() {
    if (!selectedBudget) {
      categories = []
      return
    }
    loading = true
    error = ''
    try {
      categories = await exec(['budget', 'track', selectedBudget])
    } catch (e) {
      error = e.message
    } finally {
      loading = false
    }
  }

  let currentBudget = $derived(budgets.find((b) => b.id === selectedBudget))

  $effect(() => {
    void selectedBudget
    loadTrack()
  })

  loadBudgets()
</script>

<section>
  <PageHeader icon={PieChart} titleKey="budget_status.title" />

  {#if budgets.length === 0}
    <p class="muted">{$t('common.empty')}</p>
    <p><a href="#/budget">{$t('budget_status.create_first')}</a></p>
  {:else}
    <div class="field-label">{$t('budget_status.field.budget')}</div>
    <ChipPicker
      bind:value={selectedBudget}
      options={budgets.map((b) => ({ id: b.id, label: b.name, initials: b.name?.[0] ?? '?', iconBg: 'var(--accent-budget-bg)', iconColor: 'var(--accent-budget)' }))}
    />

    {#if currentBudget}
      <HeroStat
        label={currentBudget.name}
        value={money(currentBudget.actual_total, $locale)}
        subs={[
          { label: $t('budget_status.total_budget'), value: money(currentBudget.total_limit, $locale) },
          { label: $t('budget_status.remaining'), value: money(currentBudget.variance, $locale), tone: currentBudget.variance >= 0 ? 'positive' : 'negative' },
        ]}
      />
    {/if}

    {#if error}<p class="error">{error}</p>{/if}
    {#if loading}<p>{$t('common.loading')}</p>{/if}

    {#if categories.length}
      {#each categories as c (c.category_id)}
        <ListRow
          icon={Tag}
          iconBg="var(--accent-budget-bg)"
          iconColor="var(--accent-budget)"
          title={c.name}
          subtitle={`${money(c.actual, $locale)} / ${money(c.limit, $locale)}`}
          value={money(c.variance, $locale)}
          valueColor={c.variance >= 0 ? 'var(--positive)' : 'var(--negative)'}
        />
      {/each}
    {:else if !loading}
      <p class="muted">{$t('common.empty')}</p>
    {/if}
  {/if}
</section>
