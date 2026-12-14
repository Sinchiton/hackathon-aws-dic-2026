import type { ChatResponse } from '../api/client'
import type { CaseData, EvidenceItem } from '../types'

export function validCopilotIds(response: ChatResponse, data: CaseData) {
  const evidenceIds = new Set(data.evidence.map(item => item.id))
  const sourceIds = new Set(data.sources.map(source => source.id))
  const evidence = (response.evidence_ids ?? []).filter(id => evidenceIds.has(id))
  const sources = (response.source_ids ?? []).filter(id => sourceIds.has(id))
  const action = response.suggested_action && (
    response.suggested_action.type === 'focus_evidence' && evidenceIds.has(response.suggested_action.id)
      || response.suggested_action.type === 'open_source' && sourceIds.has(response.suggested_action.id)
  ) ? response.suggested_action : undefined
  return { evidence, sources, action }
}

export function evidenceById(items: EvidenceItem[], id: string) {
  return items.find(item => item.id === id)
}
