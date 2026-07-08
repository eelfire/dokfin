<script>
  import { X } from 'lucide-svelte'

  let { open = $bindable(false), title = '', children } = $props()
  let dialogEl

  $effect(() => {
    if (!dialogEl) return
    if (open && !dialogEl.open) dialogEl.showModal()
    if (!open && dialogEl.open) dialogEl.close()
  })

  function onClose() {
    open = false
  }
</script>

<dialog bind:this={dialogEl} onclose={onClose} onclick={(e) => { if (e.target === dialogEl) onClose() }}>
  <div class="sheet-header">
    <h3>{title}</h3>
    <button type="button" class="sheet-close" onclick={onClose} aria-label="Close">
      <X size={18} strokeWidth={2} aria-hidden="true" />
    </button>
  </div>
  <div class="sheet-body">
    {@render children?.()}
  </div>
</dialog>

<style>
  dialog {
    border: none;
    border-radius: var(--radius-lg) var(--radius-lg) 0 0;
    padding: var(--space-4);
    width: 100%;
    max-width: 420px;
    margin: auto 0 0;
    box-shadow: 0 -4px 24px rgba(0, 0, 0, 0.12);
  }
  dialog::backdrop {
    background: rgba(0, 0, 0, 0.4);
  }
  @media (min-width: 640px) {
    dialog {
      border-radius: var(--radius-lg);
      margin: auto;
    }
  }
  .sheet-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: var(--space-4);
  }
  .sheet-header h3 {
    margin: 0;
    font-size: 1rem;
  }
  .sheet-close {
    background: none;
    border: none;
    cursor: pointer;
    padding: var(--space-1);
    color: var(--neutral-500);
    display: flex;
  }
</style>
