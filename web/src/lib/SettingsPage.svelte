<script>
  import { t, locale, locales } from './i18n'
  import { theme } from './theme.js'
  import PageHeader from './PageHeader.svelte'
  import ChipPicker from './ChipPicker.svelte'
  import { Settings, Sun, Moon } from 'lucide-svelte'
</script>

<section>
  <PageHeader icon={Settings} titleKey="settings.title" />

  <div class="settings-section">
    <h3>{$t('settings.language')}</h3>
    <select bind:value={$locale} aria-label={$t('settings.language')}>
      {#each locales as l (l.code)}
        <option value={l.code}>{l.label}</option>
      {/each}
    </select>
  </div>

  <div class="settings-section">
    <h3>{$t('settings.appearance')}</h3>
    <ChipPicker
      bind:value={$theme}
      options={[
        { id: 'light', label: $t('settings.appearance.light'), icon: Sun },
        { id: 'dark', label: $t('settings.appearance.dark'), icon: Moon },
      ]}
    />
  </div>
</section>

<style>
  .settings-section {
    margin-bottom: var(--space-8);
  }
  .settings-section h3 {
    font-size: 0.95rem;
    margin-bottom: var(--space-2);
  }
</style>
