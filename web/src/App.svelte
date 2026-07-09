<script>
  import { t, locale, locales } from './lib/i18n'
  import { route } from './lib/router'
  import { exec } from './lib/api'
  import Home from './lib/Home.svelte'
  import NavList from './lib/NavList.svelte'
  import AddExpenseSheet from './lib/AddExpenseSheet.svelte'
  import SplitBillSheet from './lib/SplitBillSheet.svelte'
  import ContributeSheet from './lib/ContributeSheet.svelte'
  import BudgetStatusPage from './lib/BudgetStatusPage.svelte'
  import DomainPage from './lib/DomainPage.svelte'
  import CalculatorPage from './lib/CalculatorPage.svelte'
  import DetailPage from './lib/DetailPage.svelte'
  import JournalEntryPage from './lib/JournalEntryPage.svelte'
  import SetupPage from './lib/SetupPage.svelte'
  import ImportPage from './lib/ImportPage.svelte'
  import { Home as HomeIcon, FilePlus2, Sparkles, LayoutGrid, Wallet, ShoppingCart, Receipt, HandCoins, PieChart } from 'lucide-svelte'
  import entityConfig from './lib/configs/entity.js'
  import familyConfig from './lib/configs/family.js'
  import goalConfig from './lib/configs/goal.js'
  import budgetConfig from './lib/configs/budget.js'
  import budgetContributeConfig from './lib/configs/budget-contribute.js'
  import holdingConfig from './lib/configs/holding.js'
  import ledgerBookConfig from './lib/configs/ledger-book.js'
  import ledgerAccountConfig from './lib/configs/ledger-account.js'
  import sipConfig from './lib/configs/sip.js'
  import invoiceConfig from './lib/configs/invoice.js'
  import retirementConfig from './lib/configs/retirement.js'
  import loanConfig from './lib/configs/loan.js'
  import insuranceConfig from './lib/configs/insurance.js'
  import chitConfig from './lib/configs/chit.js'
  import expenseConfig from './lib/configs/expense.js'
  import realestateConfig from './lib/configs/realestate.js'
  import snapshotConfig from './lib/configs/snapshot.js'
  import backupConfig from './lib/configs/backup.js'
  import taxCapitalGainsConfig from './lib/configs/tax-capital-gains.js'
  import taxItrConfig from './lib/configs/tax-itr.js'
  import tax80cConfig from './lib/configs/tax-80c.js'
  import tax80dConfig from './lib/configs/tax-80d.js'
  import taxTdsConfig from './lib/configs/tax-tds.js'
  import retirementCorpusConfig from './lib/configs/retirement-corpus.js'
  import retirementWithdrawConfig from './lib/configs/retirement-withdraw.js'
  import retirementScoreConfig from './lib/configs/retirement-score.js'
  import loanScheduleConfig from './lib/configs/loan-schedule.js'
  import loanWhatifConfig from './lib/configs/loan-whatif.js'
  import chitDetailConfig from './lib/configs/chit-detail.js'
  import expenseDetailConfig from './lib/configs/expense-detail.js'
  import expenseSettlementConfig from './lib/configs/expense-settlement.js'
  import syncEpfoConfig from './lib/configs/sync-epfo.js'
  import syncZerodhaConfig from './lib/configs/sync-zerodha.js'

  const pages = {
    '/': { navKey: 'nav.home', icon: HomeIcon },
    '/setup': { setup: true, navKey: 'nav.setup', icon: Sparkles },
    '/more': { more: true, navKey: 'nav.more', icon: LayoutGrid },
    '/entity': { config: entityConfig, navKey: 'nav.entity' },
    '/family': { config: familyConfig, navKey: 'nav.family' },
    '/goal': { config: goalConfig, navKey: 'nav.goal' },
    '/budget': { config: budgetConfig, navKey: 'nav.budget' },
    '/budget-status': { budgetStatus: true, navKey: 'nav.budget_status', icon: PieChart },
    '/budget-contribute': { config: budgetContributeConfig, navKey: 'nav.budget_contribute' },
    '/holding': { config: holdingConfig, navKey: 'nav.holding' },
    '/sip': { config: sipConfig, navKey: 'nav.sip' },
    '/ledger-book': { config: ledgerBookConfig, navKey: 'nav.ledger_book' },
    '/ledger-account': { config: ledgerAccountConfig, navKey: 'nav.ledger_account' },
    '/journal-entry': { journal: true, navKey: 'nav.journal_entry', icon: FilePlus2 },
    '/loan': { config: loanConfig, navKey: 'nav.loan' },
    '/insurance': { config: insuranceConfig, navKey: 'nav.insurance' },
    '/realestate': { config: realestateConfig, navKey: 'nav.realestate' },
    '/chit': { config: chitConfig, navKey: 'nav.chit' },
    '/chit-detail': { detail: chitDetailConfig, navKey: 'nav.chit_detail' },
    '/expense': { config: expenseConfig, navKey: 'nav.expense' },
    '/expense-detail': { detail: expenseDetailConfig, navKey: 'nav.expense_detail' },
    '/expense-settlement': { config: expenseSettlementConfig, navKey: 'nav.expense_settlement' },
    '/invoice': { config: invoiceConfig, navKey: 'nav.invoice' },
    '/retirement': { config: retirementConfig, navKey: 'nav.retirement' },
    '/snapshot': { config: snapshotConfig, navKey: 'nav.snapshot' },
    '/backup': { config: backupConfig, navKey: 'nav.backup' },
    '/tax-capital-gains': { calc: taxCapitalGainsConfig, navKey: 'nav.tax_capital_gains' },
    '/tax-itr': { calc: taxItrConfig, navKey: 'nav.tax_itr' },
    '/tax-80c': { calc: tax80cConfig, navKey: 'nav.tax_80c' },
    '/tax-80d': { calc: tax80dConfig, navKey: 'nav.tax_80d' },
    '/tax-tds': { calc: taxTdsConfig, navKey: 'nav.tax_tds' },
    '/retirement-corpus': { calc: retirementCorpusConfig, navKey: 'nav.retirement_corpus' },
    '/retirement-withdraw': { calc: retirementWithdrawConfig, navKey: 'nav.retirement_withdraw' },
    '/retirement-score': { calc: retirementScoreConfig, navKey: 'nav.retirement_score' },
    '/loan-schedule': { calc: loanScheduleConfig, navKey: 'nav.loan_schedule' },
    '/loan-whatif': { calc: loanWhatifConfig, navKey: 'nav.loan_whatif' },
    '/sync-epfo': { upload: syncEpfoConfig, navKey: 'nav.sync_epfo' },
    '/sync-zerodha': { upload: syncZerodhaConfig, navKey: 'nav.sync_zerodha' },
  }

  // ponytail: groups are presentation only (just split the same `pages` map for the sidebar) — adding a domain still means one new entry above, nothing here.
  const groups = [
    { labelKey: null, paths: ['/'] },
    { labelKey: 'group.people', paths: ['/entity', '/family'] },
    { labelKey: 'group.planning', paths: ['/goal', '/budget', '/budget-status', '/budget-contribute', '/retirement'] },
    { labelKey: 'group.investments', paths: ['/holding', '/sip'] },
    { labelKey: 'group.ledger', paths: ['/ledger-book', '/ledger-account', '/journal-entry'] },
    { labelKey: 'group.protection', paths: ['/loan', '/insurance', '/realestate'] },
    { labelKey: 'group.shared', paths: ['/chit', '/chit-detail', '/expense', '/expense-detail', '/expense-settlement'] },
    { labelKey: 'group.business', paths: ['/invoice'] },
    { labelKey: 'group.calculators', paths: [
      '/tax-capital-gains', '/tax-itr', '/tax-80c', '/tax-80d', '/tax-tds',
      '/retirement-corpus', '/retirement-withdraw', '/retirement-score',
      '/loan-schedule', '/loan-whatif',
    ] },
    { labelKey: 'group.import', paths: ['/sync-epfo', '/sync-zerodha'] },
    { labelKey: 'group.admin', paths: ['/setup', '/snapshot', '/backup'] },
  ]

  let current = $derived(pages[$route] ?? pages['/'])

  function iconFor(path) {
    const p = pages[path]
    return p.icon ?? p.config?.icon ?? p.calc?.icon ?? p.detail?.icon ?? p.upload?.icon
  }

  let primaryBookId = $state('')
  let addExpenseOpen = $state(false)
  let splitBillOpen = $state(false)
  let contributeOpen = $state(false)
  let refreshTick = $state(0)

  // Resolved once at startup, independent of routing, so sidebar quick actions
  // work from any page — not just Home. "Most active book" mirrors what Home's
  // activity feed shows; a book switcher is out of scope (see the foundation plan).
  async function resolvePrimaryBook() {
    const books = await exec(['ledger', 'book', 'list']).catch(() => [])
    if (!Array.isArray(books) || !books.length) return
    const perBook = await Promise.all(
      books.map((b) => exec(['ledger', 'entry', 'list', '--book', b.id]).catch(() => []))
    )
    let bestIdx = 0
    for (let i = 1; i < perBook.length; i++) {
      if ((perBook[i]?.length ?? 0) > (perBook[bestIdx]?.length ?? 0)) bestIdx = i
    }
    primaryBookId = books[bestIdx].id
  }
  resolvePrimaryBook()

  function onSaved() {
    refreshTick += 1
  }
</script>

<div class="layout">
  <header>
    <strong>{$t('app.title')}</strong>
    <select bind:value={$locale} aria-label="Language">
      {#each locales as l (l.code)}
        <option value={l.code}>{l.label}</option>
      {/each}
    </select>
  </header>

  <aside>
    <div class="sidebar-quick-actions">
      <button type="button" title={$t('home.quick_add_expense')} onclick={() => { addExpenseOpen = true }}>
        <ShoppingCart size={16} aria-hidden="true" />
      </button>
      <button type="button" title={$t('home.quick_split')} onclick={() => { splitBillOpen = true }}>
        <Receipt size={16} aria-hidden="true" />
      </button>
      <button type="button" title={$t('home.quick_contribute')} onclick={() => { contributeOpen = true }}>
        <HandCoins size={16} aria-hidden="true" />
      </button>
    </div>
    <NavList {groups} {pages} currentRoute={$route} {iconFor} />
  </aside>

  <nav class="bottom-tabs">
    <a href="#/" aria-current={$route === '/' ? 'page' : undefined}>
      <HomeIcon size={20} aria-hidden="true" />
      <span>{$t('nav.home')}</span>
    </a>
    <a href="#/budget-status" aria-current={$route === '/budget-status' ? 'page' : undefined}>
      <Wallet size={20} aria-hidden="true" />
      <span>{$t('nav.budget')}</span>
    </a>
    <a href="#/more" aria-current={$route === '/more' ? 'page' : undefined}>
      <LayoutGrid size={20} aria-hidden="true" />
      <span>{$t('nav.more')}</span>
    </a>
  </nav>

  <main>
    {#key $route + '-' + refreshTick}
      {#if current.config}
        <DomainPage config={current.config} />
      {:else if current.setup}
        <SetupPage />
      {:else if current.calc}
        <CalculatorPage config={current.calc} />
      {:else if current.detail}
        <DetailPage config={current.detail} />
      {:else if current.journal}
        <JournalEntryPage />
      {:else if current.upload}
        <ImportPage config={current.upload} />
      {:else if current.more}
        <NavList {groups} {pages} currentRoute={$route} {iconFor} />
      {:else if current.budgetStatus}
        <BudgetStatusPage />
      {:else}
        <Home
          {primaryBookId}
          onAddExpense={() => { addExpenseOpen = true }}
          onSplitBill={() => { splitBillOpen = true }}
          onContribute={() => { contributeOpen = true }}
        />
      {/if}
    {/key}
  </main>

  <AddExpenseSheet bind:open={addExpenseOpen} bookId={primaryBookId} {onSaved} />
  <SplitBillSheet bind:open={splitBillOpen} {onSaved} />
  <ContributeSheet bind:open={contributeOpen} {onSaved} />
</div>
