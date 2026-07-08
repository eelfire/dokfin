<script>
  let { options, multiple = false, value = $bindable(multiple ? [] : '') } = $props()

  function isSelected(id) {
    return multiple ? value.includes(id) : value === id
  }

  function toggle(id) {
    if (multiple) {
      value = value.includes(id) ? value.filter((v) => v !== id) : [...value, id]
    } else {
      value = id
    }
  }
</script>

<div class="chip-row">
  {#each options as o (o.id)}
    <button type="button" class="chip" class:selected={isSelected(o.id)} onclick={() => toggle(o.id)}>
      <span class="chip-icon" style="background:{o.iconBg ?? 'var(--neutral-50)'}">
        {#if o.icon}
          {@const Icon = o.icon}
          <Icon size={18} strokeWidth={2} color={o.iconColor ?? 'var(--neutral-500)'} aria-hidden="true" />
        {:else}
          <span class="chip-initials" style="color:{o.iconColor ?? 'var(--neutral-500)'}">{o.initials ?? o.label?.[0] ?? '?'}</span>
        {/if}
      </span>
      <span class="chip-label">{o.label}</span>
    </button>
  {/each}
</div>

<style>
  .chip-row {
    display: flex;
    gap: var(--space-3);
    overflow-x: auto;
    padding-bottom: var(--space-1);
    margin-bottom: var(--space-3);
  }
  .chip {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-1);
    background: none;
    border: none;
    padding: 0;
    cursor: pointer;
    font: inherit;
    flex-shrink: 0;
  }
  .chip-icon {
    width: 44px;
    height: 44px;
    border-radius: 12px;
    display: flex;
    align-items: center;
    justify-content: center;
  }
  .chip.selected .chip-icon {
    outline: 2px solid var(--neutral-900);
    outline-offset: 2px;
  }
  .chip-initials {
    font-size: 0.85rem;
    font-weight: 700;
  }
  .chip-label {
    font-size: 0.66rem;
    color: var(--neutral-500);
    white-space: nowrap;
  }
</style>
