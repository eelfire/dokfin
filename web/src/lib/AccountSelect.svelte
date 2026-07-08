<script>
  import { loadAccounts } from './references.js'

  let { bookId = '', value = $bindable(''), required = false, label = 'Account' } = $props()
  let options = $state([])

  $effect(() => {
    if (!bookId) {
      options = []
      return
    }
    loadAccounts(bookId).then((rows) => {
      options = rows.map((r) => ({ id: r.id, label: r.name ?? r.id }))
    })
  })
</script>

<label>
  {label}
  <select bind:value {required} disabled={!bookId}>
    <option value="">—</option>
    {#each options as o (o.id)}
      <option value={o.id}>{o.label}</option>
    {/each}
  </select>
</label>
