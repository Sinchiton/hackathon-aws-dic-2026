import type { CaseData } from '../types'

export const ALLOWED_CASE_IDS = ['case-irregular', 'case-regular', 'case-noisy'] as const
export type AllowedCaseId = (typeof ALLOWED_CASE_IDS)[number]

export type CaseLoad =
  | { source: 'api'; data: CaseData }
  | { source: 'fixture'; data: CaseData; reason: string }

const apiBaseUrl = (): string => {
  const configured = import.meta.env.VITE_API_BASE_URL
  return typeof configured === 'string' ? configured.replace(/\/$/, '') : ''
}

export function isAllowedCaseId(value: string): value is AllowedCaseId {
  return (ALLOWED_CASE_IDS as readonly string[]).includes(value)
}

export async function fetchCase(caseId: string, signal?: AbortSignal): Promise<CaseData> {
  if (!isAllowedCaseId(caseId)) throw new Error('Case ID is not allowed')
  const base = apiBaseUrl()
  if (!base) throw new Error('VITE_API_BASE_URL is not configured')
  const response = await fetch(`${base}/cases/${encodeURIComponent(caseId)}`, { signal })
  if (!response.ok) throw new Error(`Case request failed (${response.status})`)
  const payload = await response.json() as CaseData
  return { ...payload, id: payload.id ?? payload.case_id ?? caseId }
}

export async function loadCase(caseId: string, fallback: CaseData, signal?: AbortSignal): Promise<CaseLoad> {
  try {
    return { source: 'api', data: await fetchCase(caseId, signal) }
  } catch (error) {
    const reason = error instanceof Error ? error.message : 'Unknown API error'
    return { source: 'fixture', data: fallback, reason }
  }
}
