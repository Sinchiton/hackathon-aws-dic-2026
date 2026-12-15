import type { CaseData, ModelProvenance } from '../types'
import { inspectUploadPair, type UploadSummary } from './upload'

export const ALLOWED_CASE_IDS = [
  'case-irregular', 'case-regular', 'case-noisy',
  'case-af-clean-1', 'case-af-clean-2', 'case-normal-1', 'case-normal-2',
  'case-other-1', 'case-af-false-negative', 'case-noisy-demo',
] as const
export type AllowedCaseId = (typeof ALLOWED_CASE_IDS)[number]
export const ALLOWED_CASE_LABELS: Record<AllowedCaseId, string> = {
  'case-irregular': 'Ritmo irregular',
  'case-regular': 'Ritmo regular',
  'case-noisy': 'Señal ruidosa',
  'case-af-clean-1': 'Referencia FA · señal limpia 1',
  'case-af-clean-2': 'Referencia FA · señal limpia 2',
  'case-normal-1': 'Referencia normal 1',
  'case-normal-2': 'Referencia normal 2',
  'case-other-1': 'Referencia otro ritmo',
  'case-af-false-negative': 'Referencia FA · no marcada por el modelo',
  'case-noisy-demo': 'Señal ruidosa · pocos latidos',
}

export type UploadMode = 'catalog' | 'open' | 'off'
export interface HealthCapabilities { chat: boolean; upload: UploadMode }
export interface HealthResponse {
  status?: string
  disclaimer?: string
  capabilities?: Partial<HealthCapabilities>
  model_provenance?: ModelProvenance
}

export function normalizeCapabilities(value: unknown): HealthCapabilities {
  if (!value || typeof value !== 'object') return { chat: false, upload: 'off' }
  const capabilities = (value as HealthResponse).capabilities
  if (!capabilities || typeof capabilities !== 'object') return { chat: false, upload: 'off' }
  const upload = capabilities.upload === 'catalog' || capabilities.upload === 'open' ? capabilities.upload : 'off'
  return { chat: capabilities.chat === true, upload }
}

export type CaseLoad =
  | { source: 'api'; data: CaseData }
  | { source: 'fixture'; data: CaseData; reason: string }

const apiBaseUrl = (): string => {
  const configured = import.meta.env.VITE_API_BASE_URL
  return typeof configured === 'string' && configured.length > 0
    ? configured.replace(/\/$/, '')
    : '/api'
}

export function isAllowedCaseId(value: string): value is AllowedCaseId {
  return (ALLOWED_CASE_IDS as readonly string[]).includes(value)
}

export async function fetchCase(caseId: string, signal?: AbortSignal): Promise<CaseData> {
  if (!isAllowedCaseId(caseId)) throw new Error('Case ID is not allowed')
  const base = apiBaseUrl()
  const response = await fetch(`${base}/cases/${encodeURIComponent(caseId)}`, { signal })
  if (!response.ok) throw new Error(`Case request failed (${response.status})`)
  const payload = await response.json() as CaseData
  return { ...payload, id: payload.id ?? payload.case_id ?? caseId }
}

export async function fetchHealth(signal?: AbortSignal): Promise<HealthResponse> {
  const response = await fetch(`${apiBaseUrl()}/health`, { signal })
  if (!response.ok) throw new Error(`Health request failed (${response.status})`)
  return response.json() as Promise<HealthResponse>
}

export class ApiRequestError extends Error {
  constructor(public status: number, public code: string, message: string) { super(message) }
}

async function jsonError(response: Response, mapper: (status: number, code?: string) => string = mapAnalyzeError) {
  let code = ''
  try { code = String((await response.json() as { error?: unknown }).error ?? '') } catch { /* error genérico */ }
  return new ApiRequestError(response.status, code, mapper(response.status, code))
}

export function mapAnalyzeError(status: number, code = '') {
  if (status === 413 || code === 'payload_too_large') return 'El par supera el límite de 96 KB.'
  if (status === 415 || code === 'unsupported_media_type') return 'La API requiere un cuerpo JSON con Content-Type application/json.'
  if (status === 422 && code === 'not_in_catalog') return 'Este par no está en el catálogo público permitido.'
  if (status === 422 || code === 'invalid_record') return 'El registro no es válido: revisa la cabecera y el archivo de señal.'
  if (status === 400) return 'La solicitud no es válida. Revisa el par elegido.'
  if (status === 404) return 'La carga no está habilitada en este despliegue.'
  return 'No se pudo analizar el par. Puedes corregirlo y reintentar.'
}

export async function analyzeUpload(files: File[] | FileList, signal?: AbortSignal): Promise<CaseData> {
  const summary: UploadSummary = await inspectUploadPair(files)
  if (summary.errors.length || !summary.heaText || !summary.matBase64) {
    throw new Error(summary.errors[0] ?? 'El par de archivos no está listo para analizar.')
  }
  const response = await fetch(`${apiBaseUrl()}/analyze`, {
    method: 'POST', signal, headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ hea: summary.heaText, mat_b64: summary.matBase64 }),
  })
  if (!response.ok) throw await jsonError(response)
  return await response.json() as CaseData
}

export interface ChatResponse {
  origin: 'bedrock' | string
  answer: string
  evidence_ids?: string[]
  source_ids?: string[]
  limitations?: string[]
  suggested_action?: { type: 'focus_evidence' | 'open_source'; id: string } | null
}

export function mapChatError(status: number, code = '') {
  if (code === 'question_too_long') return 'La pregunta supera el límite de caracteres: acórtala. Tu texto se conserva.'
  if (code === 'token_expired') return 'El contexto del análisis expiró: vuelve a abrir el caso o a analizar el archivo. Tu texto se conserva.'
  if (code === 'conversation_expired' || code === 'invalid_conversation_token') return 'La conversación expiró: inicia una nueva. Tu texto se conserva.'
  if (code === 'response_rejected') return 'La respuesta no superó la validación y se descartó. Puedes reintentar.'
  if (status === 401 || code === 'invalid_token') return 'El análisis expiró: vuelve a analizar.'
  if (status === 429 || code === 'throttled') return 'Se alcanzó el límite de consultas: espera un momento y reintenta.'
  if (status === 503 || code === 'chat_unavailable') return 'El copiloto no está disponible.'
  if (status === 400 || code === 'invalid_request') return 'El servicio rechazó la solicitud (no necesariamente por su longitud). Tu texto se conserva: puedes reintentar.'
  return 'No se pudo consultar el copiloto. Puedes reintentar.'
}

export async function askCopilot(analysisToken: string, question: string, signal?: AbortSignal, focusEvidenceId?: string): Promise<ChatResponse> {
  const payload: { analysis_token: string; question: string; focus_evidence_id?: string } = { analysis_token: analysisToken, question }
  if (focusEvidenceId) payload.focus_evidence_id = focusEvidenceId
  const response = await fetch(`${apiBaseUrl()}/chat`, {
    method: 'POST', signal, headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(payload),
  })
  if (!response.ok) throw await jsonError(response, mapChatError)
  return await response.json() as ChatResponse
}

export async function loadCase(caseId: string, fallback: CaseData, signal?: AbortSignal): Promise<CaseLoad> {
  try {
    return { source: 'api', data: await fetchCase(caseId, signal) }
  } catch (error) {
    const reason = error instanceof Error ? error.message : 'Unknown API error'
    return { source: 'fixture', data: fallback, reason }
  }
}
