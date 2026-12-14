import { describe, expect, it } from 'vitest'
import { validCopilotIds } from './validation'
import { FIXTURES } from '../fixtures'

describe('ids del copiloto', () => {
  it('solo expone botones para ids presentes en el caso', () => {
    const data = FIXTURES[0]
    const result = validCopilotIds({ origin: 'bedrock', answer: 'Respuesta', evidence_ids: ['ev-support', 'ev-inexistente'], source_ids: ['src-physionet-challenge-2017', 'src-inexistente'], suggested_action: { type: 'focus_evidence', id: 'ev-inexistente' } }, data)
    expect(result.evidence).toEqual(['ev-support'])
    expect(result.sources).toEqual(['src-physionet-challenge-2017'])
    expect(result.action).toBeUndefined()
  })
})
