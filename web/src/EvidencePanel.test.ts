import { describe, expect, it } from 'vitest'
import { groupEvidence } from './EvidencePanel'
import { FIXTURES } from './fixtures'
import { parseLocator } from './api/contracts'

describe('EvidencePanel grouping', () => {
  it('keeps support, against, and uncertain evidence traceable by direction', () => {
    const items = FIXTURES[0].evidence
    expect(groupEvidence(items, 'support')).toHaveLength(0)
    expect(groupEvidence(items, 'against')[0].id).toBe('ev-support')
    expect(groupEvidence(items, 'uncertain')[0].source_ids).toContain('src-physionet')
  })
})

describe('core contract parsing', () => {
  it('parses the tagged signal locator used by the ECG viewer', () => {
    expect(parseLocator({ kind: 'signal', channel: 'lead-I', start_sample: 10, end_sample: 42, sampling_hz: 250 })).toEqual({ kind: 'signal', channel: 'lead-I', start_sample: 10, end_sample: 42, sampling_hz: 250 })
  })

  it('rejects an untagged locator', () => {
    expect(() => parseLocator({ start_sample: 1, end_sample: 2 })).toThrow('kind')
  })
})
