import { describe, expect, it } from 'vitest'
import { abstentionMessage } from './AbstentionBanner'

describe('abstention banner', () => {
  it('explains noise abstention without making a clinical claim', () => {
    expect(abstentionMessage('noise')).toContain('Calidad de señal insuficiente')
  })

  it('preserves an unknown API reason for auditability', () => {
    expect(abstentionMessage('future_reason')).toBe('future_reason')
  })
})
