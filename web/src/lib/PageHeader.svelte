<script>
  import { t } from './i18n'

  let { icon, titleKey } = $props()
</script>

<h2 class="page-header">
  {#if icon}
    {@const Icon = icon}
    <Icon size={22} strokeWidth={2} aria-hidden="true" />
  {/if}
  {$t(titleKey)}
</h2>
