// ponytail: name-based heuristics, not a schema — good enough to mute technical
// columns (ids, timestamps) and highlight the one a human actually reads first.
const MUTED_PATTERN = /(^id$|_id$|created_at|_at$)/i

export function isMuted(column) {
  return MUTED_PATTERN.test(column)
}

export function primaryColumn(columns) {
  if (columns.includes('name')) return 'name'
  return columns.find((c) => !isMuted(c)) ?? columns[0]
}
