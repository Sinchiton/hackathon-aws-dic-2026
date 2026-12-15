import { describe, expect, it } from 'vitest'
import { abstentionMessage } from './AbstentionBanner'

describe('abstention banner', () => {
  it('explains noise abstention without making a clinical claim', () => {
    expect(abstentionMessage('noise')).toContain('Calidad de señal limitada')
  })

  it('never shows an unknown API reason as a raw code', () => {
    expect(abstentionMessage('future_reason')).not.toContain('future_reason')
  })
})
