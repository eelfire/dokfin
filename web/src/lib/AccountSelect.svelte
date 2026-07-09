<script>
  import { loadAccounts } from './references.js'
  import ChipPicker from './ChipPicker.svelte'

  let { bookId = '', value = $bindable(''), label = 'Account' } = $props()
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

<div class="field-label">{label}</div>
<ChipPicker bind:value {options} />
