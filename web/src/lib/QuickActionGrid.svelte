<script>
  import { t } from './i18n'
  import { navigate } from './router.js'

  let { actions } = $props()
</script>

<div class="quick-action-grid">
  {#each actions as a (a.labelKey)}
    {@const Icon = a.icon}
    <button type="button" class="quick-action" onclick={() => a.onClick ? a.onClick() : navigate(a.href)}>
      <span class="quick-action-icon" style="background:{a.iconBg}">
        <Icon size={22} strokeWidth={2} color={a.iconColor} aria-hidden="true" />
      </span>
      <span class="quick-action-label">{$t(a.labelKey)}</span>
    </button>
  {/each}
</div>

<style>
  .quick-action-grid {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: var(--space-3);
    margin-bottom: var(--space-4);
  }
  @media (max-width: 480px) {
    .quick-action-grid { grid-template-columns: repeat(2, 1fr); }
  }
  .quick-action {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-1);
    background: none;
    border: none;
    padding: var(--space-2);
    cursor: pointer;
    font: inherit;
  }
  .quick-action-icon {
    width: 46px;
    height: 46px;
    border-radius: 50%;
    display: flex;
    align-items: center;
    justify-content: center;
  }
  .quick-action-label {
    font-size: 0.68rem;
    font-weight: 600;
    color: var(--neutral-900);
    text-align: center;
    line-height: 1.15;
  }
</style>
