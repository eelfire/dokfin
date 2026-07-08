const intlLocale = { en: 'en-IN', gu: 'gu-IN', hi: 'hi-IN' }

export function money(n, localeCode) {
  return new Intl.NumberFormat(intlLocale[localeCode] ?? 'en-IN', {
    style: 'currency',
    currency: 'INR',
    maximumFractionDigits: 0,
  }).format(n ?? 0)
}
