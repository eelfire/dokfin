<script>
  import { onMount } from 'svelte'
  import { loadEntities } from './references.js'

  let { value = $bindable(''), required = false, label = 'Entity' } = $props()

  let options = $state([])

  onMount(async () => {
    const rows = await loadEntities()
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
