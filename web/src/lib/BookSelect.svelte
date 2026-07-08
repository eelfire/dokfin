<script>
  import { onMount } from 'svelte'
  import { loadBooks } from './references.js'

  let { value = $bindable(''), required = false, label = 'Book' } = $props()
  let options = $state([])

  onMount(async () => {
    const rows = await loadBooks()
    options = rows.map((r) => ({ id: r.id, label: r.name ?? r.id }))
  })
</script>

<label>
  {label}
  <select bind:value {required}>
    <option value="">—</option>
    {#each options as o (o.id)}
      <option value={o.id}>{o.label}</option>
    {/each}
  </select>
</label>
