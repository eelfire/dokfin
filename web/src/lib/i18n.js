import { writable, derived } from 'svelte/store'
import en from '../locales/en.json'
import gu from '../locales/gu.json'
import hi from '../locales/hi.json'

export const locales = [
  { code: 'en', label: 'English' },
  { code: 'gu', label: 'ગુજરાતી' },
  { code: 'hi', label: 'हिन्दी' },
]

const dicts = { en, gu, hi }
const saved = typeof localStorage !== 'undefined' ? localStorage.getItem('locale') : null

export const locale = writable(saved && dicts[saved] ? saved : 'en')
locale.subscribe((l) => {
  if (typeof localStorage !== 'undefined') localStorage.setItem('locale', l)
})

// $t('some.key') in templates — derived store of a lookup function, same pattern as svelte-i18n's $_.
export const t = derived(locale, ($locale) => (key) => dicts[$locale]?.[key] ?? dicts.en[key] ?? key)
