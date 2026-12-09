import { describe, it, expect } from 'vitest'
import { normalizeTime, localDateTime, safeISO } from './slotTime'

describe('slotTime', () => {
  it('normalises common time spellings', () => {
    expect(normalizeTime('11:00')).toBe('11:00')
    expect(normalizeTime('11h')).toBe('11:00')
    expect(normalizeTime('9h05')).toBe('09:05')
    expect(normalizeTime('11:00:00')).toBe('11:00')
    expect(normalizeTime('1130')).toBe('11:30')
  })
  it('rejects unusable times', () => {
    for (const v of ['', null, undefined, 'abc', '25:00', '10:75']) expect(normalizeTime(v as string)).toBeNull()
  })
  it('never yields an invalid Date', () => {
    expect(localDateTime('2026-12-09', '')).toBeNull()
    expect(localDateTime('', '11:00')).toBeNull()
    expect(localDateTime('2026-12-09', '11h')?.getHours()).toBe(11)
    expect(safeISO(new Date('nope'))).toBeNull()
    expect(safeISO(localDateTime('2026-12-09', '11:00'))).toMatch(/Z$/)
  })
})
