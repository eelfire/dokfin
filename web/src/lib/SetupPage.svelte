<script>
  import { t } from './i18n'
  import { exec } from './api'
  import { clearReferenceCache } from './references.js'
  import { navigate } from './router.js'
  import PageHeader from './PageHeader.svelte'
  import { Sparkles } from 'lucide-svelte'

  let familyName = $state('')
  let yourName = $state('')
  let error = $state('')
  let loading = $state(false)

  function slug(s) {
    return s.trim().toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '')
  }

  async function runSetup(event) {
    event.preventDefault()
    error = ''
    loading = true
    try {
      const entityId = `entity-${slug(yourName)}`
      const bookId = `book-${slug(familyName)}`
      await exec(['entity', 'create', '--id', entityId, '--name', yourName, '--type', 'individual'])
      await exec(['family', 'create', '--id', `member-${slug(yourName)}`, '--name', yourName, '--relation', 'self', '--entity-id', entityId])
      await exec(['ledger', 'book', 'create', '--id', bookId, '--name', familyName, '--entity-id', entityId])
      for (const [acctId, acctName, acctType] of [
        ['acct-bank', 'Bank Savings', 'asset'],
        ['acct-cash', 'Cash', 'asset'],
        ['acct-income', 'Income', 'income'],
        ['acct-expense', 'Expenses', 'expense'],
      ]) {
        await exec(['ledger', 'account', 'create', '--id', acctId, '--book', bookId, '--name', acctName, '--type', acctType])
      }
      // Default expense categories, as children of the generic Expenses account,
      // so the Add Expense flow has something real to pick from on day one —
      // families can add more via the Ledger Accounts page later.
      for (const [acctId, acctName] of [
        ['acct-expense-grocery', 'Grocery'],
        ['acct-expense-utilities', 'Utilities'],
        ['acct-expense-medical', 'Medical'],
        ['acct-expense-other', 'Other'],
      ]) {
        await exec(['ledger', 'account', 'create', '--id', acctId, '--book', bookId, '--name', acctName, '--type', 'expense', '--parent-id', 'acct-expense'])
      }
      clearReferenceCache()
      localStorage.setItem('dokfin-setup-done', '1')
      navigate('/')
    } catch (e) {
      error = e.message
    } finally {
      loading = false
    }
  }
</script>

<section>
  <PageHeader icon={Sparkles} titleKey="setup.title" />
  <p>{$t('setup.intro')}</p>
  {#if error}<p class="error">{error}</p>{/if}
  <form onsubmit={runSetup}>
    <label>{$t('setup.your_name')}<input bind:value={yourName} required /></label>
    <label>{$t('setup.family_name')}<input bind:value={familyName} required /></label>
    <button type="submit" disabled={loading}>{loading ? $t('common.loading') : $t('setup.submit')}</button>
  </form>
  <p><a href="#/" onclick={() => navigate('/')}>{$t('setup.skip')}</a></p>
</section>
