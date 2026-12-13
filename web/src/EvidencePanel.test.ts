import { describe, expect, it } from 'vitest'
import { groupEvidence } from './EvidencePanel'
import { FIXTURES } from './fixtures'

describe('EvidencePanel grouping', () => {
  it('keeps support, against, and uncertain evidence traceable by direction', () => {
    const items = FIXTURES[0].evidence
    expect(groupEvidence(items, 'support')).toHaveLength(0)
    expect(groupEvidence(items, 'against')[0].id).toBe('ev-support')
    expect(groupEvidence(items, 'uncertain')[0].source_ids).toContain('src-physionet')
  })
})
