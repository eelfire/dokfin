import { exec } from './api'

let entityCache = null
let bookCache = null
const accountCache = new Map()

export async function loadEntities() {
  if (!entityCache) entityCache = await exec(['entity', 'list'])
  return entityCache
}

export async function loadBooks() {
  if (!bookCache) bookCache = await exec(['ledger', 'book', 'list'])
  return bookCache
}

export async function loadAccounts(bookId) {
  if (!bookId) return []
  if (!accountCache.has(bookId)) {
    const rows = await exec(['ledger', 'account', 'list', '--book', bookId])
    accountCache.set(bookId, rows)
  }
  return accountCache.get(bookId)
}

export function clearReferenceCache() {
  entityCache = null
  bookCache = null
  accountCache.clear()
}
