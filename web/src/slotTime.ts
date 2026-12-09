// Pure, dependency-free helpers turning the editor's date/time strings into instants.
// They never throw: callers decide what to do with `null` (keep the previous value,
// show a validation message) instead of letting `toISOString()` crash the render.

/** Normalises "9:05", "11h", "11h30", "1130" or "11:00:00" to "HH:MM"; null if unusable. */
export function normalizeTime(raw: string | null | undefined): string | null {
  if (!raw) return null
  const m = /^\s*(\d{1,2})\s*(?:[:hH]\s*(\d{1,2})?(?:[:]\d{1,2})?)?\s*$/.exec(raw) ?? /^\s*(\d{2})(\d{2})\s*$/.exec(raw)
  if (!m) return null
  const h = Number(m[1])
  const min = m[2] === undefined ? 0 : Number(m[2])
  if (h > 23 || min > 59) return null
  return `${String(h).padStart(2, '0')}:${String(min).padStart(2, '0')}`
}

/** Local Date for "YYYY-MM-DD" + time, or null when either part is malformed. */
export function localDateTime(date: string | null | undefined, time: string | null | undefined): Date | null {
  const t = normalizeTime(time)
  if (!t || !date || !/^\d{4}-\d{2}-\d{2}$/.test(date)) return null
  const d = new Date(`${date}T${t}:00`)
  return Number.isNaN(d.getTime()) ? null : d
}

/** ISO string of a Date, or null when the Date is invalid (never throws). */
export function safeISO(d: Date | null | undefined): string | null {
  return d && !Number.isNaN(d.getTime()) ? d.toISOString() : null
}
