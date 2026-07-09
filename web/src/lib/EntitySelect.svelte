<script>
  import { onMount } from 'svelte'
  import { loadEntities } from './references.js'
  import ChipPicker from './ChipPicker.svelte'

  let { value = $bindable(''), label = 'Entity' } = $props()

  let options = $state([])

  onMount(async () => {
    const rows = await loadEntities()
    options = rows.map((r) => ({ id: r.id, label: r.name ?? r.id }))
  })
</script>

<div class="field-label">{label}</div>
<ChipPicker bind:value {options} />
