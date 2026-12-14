import { describe, expect, it } from 'vitest'
import { FIXTURES } from './fixtures'
import { abstentionReasonLabel, mapAnalysisState, narrativeOrigin } from './AnalysisSummary'

describe('AnalysisSummary state mapping', () => {
  it('maps the three fixture recommendations and abstention', () => {
    expect(mapAnalysisState(FIXTURES[0], { source: 'api' }).state).toBe('review')
    expect(mapAnalysisState(FIXTURES[1], { source: 'api' }).state).toBe('routine')
    expect(mapAnalysisState(FIXTURES[2], { source: 'api' }).state).toBe('abstain')
  })

  it('maps loading and API fallback separately', () => {
    expect(mapAnalysisState(FIXTURES[0], { loading: true, source: 'fixture' }).title).toBe('Analizando…')
    expect(mapAnalysisState(FIXTURES[0], { source: 'fixture', fallbackReason: 'offline' }).state).toBe('error')
  })

  it('maps indeterminate and reacquire recommendations without a score claim', () => {
    const indeterminate = { ...FIXTURES[0], recommendation: { ...FIXTURES[0].recommendation, action: 'INDETERMINATE' as const } }
    const reacquire = { ...FIXTURES[0], recommendation: { ...FIXTURES[0].recommendation, action: 'REACQUIRE_FOR_REVIEW' as const }, prediction: null }
    expect(mapAnalysisState(indeterminate, { source: 'api' }).state).toBe('indeterminate')
    expect(mapAnalysisState(reacquire, { source: 'api' }).abstention).toBe(true)
  })

  it('labels insufficient beats as an abstention reason', () => {
    expect(abstentionReasonLabel('insufficient_beats')).toBe('latidos insuficientes o incoherentes')
  })
})

describe('narrativeOrigin', () => {
  it('does not claim Bedrock for template text', () => {
    expect(narrativeOrigin('template')).not.toMatch(/Bedrock/)
    expect(narrativeOrigin('bedrock')).toMatch(/Bedrock/)
  })
})
