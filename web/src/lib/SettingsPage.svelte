<script>
  import { t, locale, locales } from './i18n'
  import { theme } from './theme.js'
  import { exec } from './api'
  import { navigate } from './router.js'
  import PageHeader from './PageHeader.svelte'
  import ChipPicker from './ChipPicker.svelte'
  import { Settings, Sun, Moon, Sparkles, Archive, Camera } from 'lucide-svelte'
  import ListRow from './ListRow.svelte'

  // null = still loading, false = no self entity yet (fresh DB, Setup not run), object = loaded
  let selfEntity = $state(null)
  let profileForm = $state({ name: '', pan: '', aadhaar: '', dob: '' })
  let profileError = $state('')
  let profileSaving = $state(false)
  let profileSaved = $state(false)

  async function loadProfile() {
    try {
      const members = await exec(['family', 'list'])
      const self = Array.isArray(members) ? members.find((m) => m.relation === 'self') : null
      if (!self?.entity_id) {
        selfEntity = false
        return
      }
      const entity = await exec(['entity', 'get', self.entity_id])
      selfEntity = entity
      profileForm = {
        name: entity.name ?? '',
        pan: entity.pan ?? '',
        aadhaar: entity.aadhaar ?? '',
        dob: entity.dob ?? '',
      }
    } catch {
      selfEntity = false
    }
  }
  loadProfile()

  async function saveProfile(event) {
    event.preventDefault()
    profileError = ''
    profileSaved = false
    if (!profileForm.name.trim()) {
      profileError = $t('error.required')
      return
    }
    profileSaving = true
    const args = ['entity', 'update', selfEntity.id, '--name', profileForm.name]
    if (profileForm.pan) args.push('--pan', profileForm.pan)
    if (profileForm.aadhaar) args.push('--aadhaar', profileForm.aadhaar)
    if (profileForm.dob) args.push('--dob', profileForm.dob)
    try {
      await exec(args)
      profileSaved = true
    } catch (e) {
      profileError = e.message
    } finally {
      profileSaving = false
    }
  }

  let fiscalYearStart = $state('')
  let fyError = $state('')
  let fySaving = $state(false)
  let fySaved = $state(false)

  async function loadSettings() {
    try {
      const settings = await exec(['config', 'show'])
      fiscalYearStart = settings?.fiscal_year_start ?? ''
    } catch {
      // config show only fails if the DB itself is unreachable; nothing useful to show here
    }
  }
  loadSettings()

  async function saveFiscalYear(event) {
    event.preventDefault()
    fyError = ''
    fySaved = false
    fySaving = true
    try {
      await exec(['config', 'set', '--fiscal-year-start', fiscalYearStart])
      fySaved = true
    } catch (e) {
      fyError = e.message
    } finally {
      fySaving = false
    }
  }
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

  <div class="settings-section">
    <h3>{$t('settings.profile')}</h3>
    {#if selfEntity === null}
      <p>{$t('common.loading')}</p>
    {:else if selfEntity === false}
      <p class="muted">
        {$t('settings.profile.no_self_entity')}
        <a href="#/setup" onclick={() => navigate('/setup')}>{$t('nav.setup')}</a>
      </p>
    {:else}
      <form onsubmit={saveProfile}>
        <div class="field-row">
          <label>{$t('entity.field.name')}<input bind:value={profileForm.name} required /></label>
          <label>{$t('entity.field.pan')}<input bind:value={profileForm.pan} /></label>
          <label>{$t('entity.field.aadhaar')}<input bind:value={profileForm.aadhaar} /></label>
          <label>{$t('entity.field.dob')}<input type="date" bind:value={profileForm.dob} /></label>
        </div>
        {#if profileError}<p class="error">{profileError}</p>{/if}
        {#if profileSaved}<p class="success">{$t('action.save')} ✓</p>{/if}
        <button type="submit" disabled={profileSaving}>
          {profileSaving ? $t('common.loading') : $t('action.save')}
        </button>
      </form>
    {/if}
  </div>

  <div class="settings-section">
    <h3>{$t('settings.fiscal_year')}</h3>
    <form onsubmit={saveFiscalYear}>
      <div class="field-row">
        <label>
          {$t('settings.fiscal_year.label')}
          <input bind:value={fiscalYearStart} placeholder="MM-DD or YYYY-MM-DD" />
        </label>
      </div>
      {#if fyError}<p class="error">{fyError}</p>{/if}
      {#if fySaved}<p class="success">{$t('action.save')} ✓</p>{/if}
      <button type="submit" disabled={fySaving}>
        {fySaving ? $t('common.loading') : $t('action.save')}
      </button>
    </form>
  </div>

  <div class="settings-section">
    <h3>{$t('settings.data')}</h3>
    <ListRow icon={Sparkles} title={$t('settings.data.setup')} onclick={() => navigate('/setup')} />
    <ListRow icon={Archive} title={$t('settings.data.backup')} onclick={() => navigate('/backup')} />
    <ListRow icon={Camera} title={$t('settings.data.snapshot')} onclick={() => navigate('/snapshot')} />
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
