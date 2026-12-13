import { describe, expect, it } from 'vitest'
import { sourceAttributionText } from './SourceAttribution'

describe('source attribution', () => {
  it('uses API attribution before the record name', () => {
    expect(sourceAttributionText({ attribution: 'ODC-B 1.0', source_record: 'A00001' })).toBe('ODC-B 1.0')
  })

  it('keeps the fixture fallback visible', () => {
    expect(sourceAttributionText({ attribution: null, source_record: null })).toBe('Datos de ejemplo')
  })
})
