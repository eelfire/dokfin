// One generic call mirroring `dokfin <args...> --format json` — the server runs the
// same clap parser/dispatch as the CLI, so this is the only function this file needs.
export async function exec(args) {
  const res = await fetch('/api/exec', {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ args }),
  })
  const text = await res.text()
  const data = text ? JSON.parse(text) : null
  if (!res.ok) throw new Error(data?.error ?? `Request failed (${res.status})`)
  return data
}

export async function schema() {
  const res = await fetch('/api/schema')
  return res.json()
}
