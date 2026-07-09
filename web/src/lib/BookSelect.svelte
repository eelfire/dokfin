<script>
  import { onMount } from 'svelte'
  import { loadBooks } from './references.js'
  import ChipPicker from './ChipPicker.svelte'

  let { value = $bindable(''), label = 'Book' } = $props()
  let options = $state([])

  onMount(async () => {
    const rows = await loadBooks()
    options = rows.map((r) => ({ id: r.id, label: r.name ?? r.id }))
  })
</script>

<div class="field-label">{label}</div>
<ChipPicker bind:value {options} />
