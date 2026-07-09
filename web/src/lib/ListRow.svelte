<script>
  let {
    icon,
    iconBg = 'var(--neutral-50)',
    iconColor = 'var(--neutral-500)',
    title,
    subtitle = '',
    value = '',
    valueColor = 'var(--neutral-900)',
    badge = '',
    badgeBg = 'var(--neutral-50)',
    badgeColor = 'var(--neutral-500)',
    onclick = null,
  } = $props()
</script>

<svelte:element
  this={onclick ? 'button' : 'div'}
  type={onclick ? 'button' : undefined}
  role={onclick ? 'button' : undefined}
  tabindex={onclick ? 0 : undefined}
  class="list-row"
  {onclick}
>
  {#if icon}
    {@const Icon = icon}
    <div class="list-row-icon" style="background:{iconBg}">
      <Icon size={16} strokeWidth={2} color={iconColor} aria-hidden="true" />
    </div>
  {/if}
  <div class="list-row-text">
    <div class="list-row-title">{title}</div>
    {#if subtitle}<div class="list-row-subtitle">{subtitle}</div>{/if}
  </div>
  {#if badge}
    <span class="list-row-badge" style="background:{badgeBg};color:{badgeColor}">{badge}</span>
  {:else if value}
    <div class="list-row-value" style="color:{valueColor}">{value}</div>
  {/if}
</svelte:element>

<style>
  .list-row {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-3);
    border: 1px solid var(--neutral-200);
    border-radius: var(--radius-md);
    margin-bottom: var(--space-2);
  }
  button.list-row {
    width: 100%;
    text-align: left;
    background: none;
    font: inherit;
    cursor: pointer;
  }
  .list-row-icon {
    width: 34px;
    height: 34px;
    border-radius: var(--radius-sm);
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }
  .list-row-text {
    flex: 1;
    min-width: 0;
  }
  .list-row-title {
    font-size: 0.85rem;
    font-weight: 600;
    color: var(--neutral-900);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .list-row-subtitle {
    font-size: 0.72rem;
    color: var(--neutral-300);
  }
  .list-row-value {
    font-size: 0.85rem;
    font-weight: 700;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
  .list-row-badge {
    font-size: 0.68rem;
    font-weight: 700;
    padding: 0.15rem 0.55rem;
    border-radius: 999px;
    white-space: nowrap;
  }
</style>
