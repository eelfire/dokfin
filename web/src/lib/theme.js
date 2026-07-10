import { writable } from 'svelte/store'

// Mirrors i18n.js's locale store: persists to localStorage, and (since Svelte stores
// invoke subscribers immediately on subscribe) applying the saved value happens just by
// importing this module for its side effect — see main.js.
const saved = typeof localStorage !== 'undefined' ? localStorage.getItem('theme') : null

export const theme = writable(saved === 'dark' ? 'dark' : 'light')

theme.subscribe((v) => {
  if (typeof document !== 'undefined') document.documentElement.dataset.theme = v
  if (typeof localStorage !== 'undefined') localStorage.setItem('theme', v)
})
