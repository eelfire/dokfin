import { writable } from 'svelte/store'

// ponytail: hash routing — no server-side SPA-fallback config needed for deep links/refresh.
function currentPath() {
  return (typeof location !== 'undefined' ? location.hash.slice(1) : '') || '/'
}

export const route = writable(currentPath())

if (typeof window !== 'undefined') {
  window.addEventListener('hashchange', () => route.set(currentPath()))
}

export function navigate(path) {
  location.hash = path
}
