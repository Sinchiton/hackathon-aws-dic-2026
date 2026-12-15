import { useCallback, useEffect, useRef, useState } from 'react'
import { analyzeUpload, fetchCase, isAllowedCaseId, type AllowedCaseId } from '../api/client'
import { FIXTURES } from '../fixtures'
import type { CaseData } from '../types'

export type FlowState = 'home' | 'intake' | 'validating' | 'analyzing' | 'result' | 'error'
export const EXAMPLE_FALLBACK_REASON = 'Datos de ejemplo: la API no respondió'

export type HashRoute =
  | { kind: 'home' }
  | { kind: 'intake'; message?: string }
  | { kind: 'case'; caseId: AllowedCaseId }

export interface AnalysisFlow {
  state: FlowState
  caseId?: string
  data?: CaseData
  source: 'api' | 'fixture'
  fallbackReason: string
  errorMessage: string
  routeError: string
  selectCase: (caseId: string) => void
  analyzeUpload: (files: File[]) => void
  analyzeSelected: () => void
  cancelAnalysis: () => void
  retry: () => void
  showExample: () => void
  goHome: () => void
  goToCases: () => void
  goToNewAnalysis: () => void
}

export function parseHash(hash: string): HashRoute {
  const value = hash.replace(/^#/, '') || '/'
  if (value === '/') return { kind: 'home' }
  if (value === '/nuevo') return { kind: 'intake' }
  const match = value.match(/^\/caso\/([^/]+)$/)
  if (!match) return { kind: 'intake', message: 'La ruta no corresponde a un caso permitido.' }
  let caseId = match[1]
  try { caseId = decodeURIComponent(caseId) } catch { /* se informa como ID inválido */ }
  if (isAllowedCaseId(caseId)) return { kind: 'case', caseId }
  return { kind: 'intake', message: `El caso “${caseId}” no está permitido. Elige uno de los casos públicos.` }
}

export type FlowEvent = 'SELECT_CASE' | 'BEGIN_ANALYSIS' | 'RESOLVE' | 'FAIL' | 'CANCEL' | 'RETRY' | 'RESET'

export function transition(state: FlowState, event: FlowEvent): FlowState {
  const transitions: Record<FlowState, Partial<Record<FlowEvent, FlowState>>> = {
    home: { SELECT_CASE: 'validating', RESET: 'home' },
    intake: { SELECT_CASE: 'validating', RESET: 'home' },
    validating: { BEGIN_ANALYSIS: 'analyzing', RESET: 'home', SELECT_CASE: 'validating' },
    analyzing: { RESOLVE: 'result', FAIL: 'error', CANCEL: 'validating', RESET: 'home' },
    result: { SELECT_CASE: 'validating', RESET: 'home', BEGIN_ANALYSIS: 'analyzing' },
    error: { RETRY: 'analyzing', RESET: 'home', SELECT_CASE: 'validating' },
  }
  return transitions[state][event] ?? state
}

export function isCurrentResponse(
  requestId: number,
  activeRequestId: number,
  caseId: string,
  activeCaseId: string,
  signal: AbortSignal,
) {
  return requestId === activeRequestId && caseId === activeCaseId && !signal.aborted
}

const fixtureFor = (caseId: AllowedCaseId) => FIXTURES.find(item => item.id === caseId) ?? FIXTURES[0]
const caseHash = (caseId: AllowedCaseId) => `#/caso/${encodeURIComponent(caseId)}`

export function useAnalysisFlow(): AnalysisFlow {
  const [route, setRoute] = useState<HashRoute>(() => parseHash(window.location.hash))
  const [flow, setFlow] = useState<Omit<AnalysisFlow, 'selectCase' | 'analyzeUpload' | 'analyzeSelected' | 'cancelAnalysis' | 'retry' | 'showExample' | 'goHome' | 'goToCases' | 'goToNewAnalysis'>>(() => ({
    state: route.kind === 'home' ? 'home' : 'intake',
    caseId: route.kind === 'case' ? route.caseId : undefined,
    source: 'fixture', fallbackReason: '', errorMessage: '', routeError: route.kind === 'intake' ? route.message ?? '' : '',
  }))
  const requestId = useRef(0)
  const controller = useRef<AbortController>()
  const activeCase = useRef<AllowedCaseId>()
  const lastUploadFiles = useRef<File[]>()

  const invalidateRequest = useCallback(() => {
    requestId.current += 1
    controller.current?.abort()
    controller.current = undefined
  }, [])

  const runAnalysis = useCallback(async (caseId: AllowedCaseId) => {
    invalidateRequest()
    lastUploadFiles.current = undefined
    const currentId = requestId.current
    const abortController = new AbortController()
    controller.current = abortController
    activeCase.current = caseId
    setFlow(previous => ({ ...previous, state: 'analyzing', caseId, errorMessage: '', fallbackReason: '' }))
    try {
      const data = await fetchCase(caseId, abortController.signal)
      if (!isCurrentResponse(currentId, requestId.current, caseId, activeCase.current ?? '', abortController.signal)) return
      setFlow({ state: 'result', caseId, data, source: 'api', fallbackReason: '', errorMessage: '', routeError: '' })
    } catch (error) {
      if (!isCurrentResponse(currentId, requestId.current, caseId, activeCase.current ?? '', abortController.signal)) return
      const message = error instanceof Error ? error.message : 'La API no respondió con un error legible.'
      setFlow(previous => ({ ...previous, state: 'error', caseId, errorMessage: message, fallbackReason: '', source: 'api' }))
    }
  }, [invalidateRequest])

  const runUpload = useCallback(async (files: File[]) => {
    invalidateRequest()
    const currentId = requestId.current
    const abortController = new AbortController()
    controller.current = abortController
    activeCase.current = undefined
    lastUploadFiles.current = files
    setFlow(previous => ({ ...previous, state: 'analyzing', caseId: undefined, errorMessage: '', fallbackReason: '' }))
    try {
      const data = await analyzeUpload(files, abortController.signal)
      if (currentId !== requestId.current || abortController.signal.aborted) return
      setFlow({ state: 'result', caseId: data.id ?? data.case_id, data, source: 'api', fallbackReason: '', errorMessage: '', routeError: '' })
    } catch (error) {
      if (currentId !== requestId.current || abortController.signal.aborted) return
      setFlow(previous => ({ ...previous, state: 'error', errorMessage: error instanceof Error ? error.message : 'No se pudo analizar el par.', source: 'api' }))
    }
  }, [invalidateRequest])

  useEffect(() => {
    const onHashChange = () => setRoute(parseHash(window.location.hash))
    window.addEventListener('hashchange', onHashChange)
    return () => window.removeEventListener('hashchange', onHashChange)
  }, [])

  useEffect(() => {
    if (route.kind === 'home') {
      invalidateRequest()
      activeCase.current = undefined
      setFlow({ state: 'home', source: 'fixture', fallbackReason: '', errorMessage: '', routeError: '' })
      return
    }
    if (route.kind === 'intake') {
      invalidateRequest()
      setFlow(previous => ({ state: previous.state === 'validating' ? 'validating' : 'intake', source: 'fixture', fallbackReason: '', errorMessage: '', routeError: route.message ?? '', caseId: previous.caseId, data: previous.data }))
      return
    }
    void runAnalysis(route.caseId)
  }, [route, invalidateRequest, runAnalysis])

  const selectCase = useCallback((value: string) => {
    if (!isAllowedCaseId(value)) return
    const caseId = value as AllowedCaseId
    activeCase.current = caseId
    if (window.location.hash.startsWith('#/caso/')) {
      window.location.hash = caseHash(caseId)
      return
    }
    const data = fixtureFor(caseId)
    setFlow({ state: 'validating', caseId, data, source: 'fixture', fallbackReason: '', errorMessage: '', routeError: '' })
    if (window.location.hash !== '#/nuevo') window.location.hash = '#/nuevo'
  }, [])

  const analyzeSelected = useCallback(() => {
    if (!activeCase.current) return
    const hash = caseHash(activeCase.current)
    if (window.location.hash === hash) void runAnalysis(activeCase.current)
    else window.location.hash = hash
  }, [runAnalysis])

  const cancelAnalysis = useCallback(() => {
    if (!activeCase.current) {
      invalidateRequest()
      setFlow(previous => ({ ...previous, state: 'intake', caseId: undefined, data: undefined, errorMessage: '', fallbackReason: '' }))
      return
    }
    invalidateRequest()
    const data = fixtureFor(activeCase.current)
    setFlow(previous => ({ ...previous, state: 'validating', data, source: 'fixture', fallbackReason: '', errorMessage: '' }))
  }, [invalidateRequest])

  const analyzeUploadFiles = useCallback((files: File[]) => { void runUpload(files) }, [runUpload])

  const retry = useCallback(() => {
    if (activeCase.current) void runAnalysis(activeCase.current)
    else if (lastUploadFiles.current) void runUpload(lastUploadFiles.current)
  }, [runAnalysis, runUpload])

  const showExample = useCallback(() => {
    if (!activeCase.current) return
    invalidateRequest()
    const caseId = activeCase.current
    const fallback = fixtureFor(caseId)
    setFlow({ state: 'result', caseId, data: fallback, source: 'fixture', fallbackReason: EXAMPLE_FALLBACK_REASON, errorMessage: '', routeError: '' })
  }, [invalidateRequest])

  const goHome = useCallback(() => { window.location.hash = '#/' }, [])
  const goToCases = useCallback(() => { window.location.hash = '#/nuevo' }, [])
  const goToNewAnalysis = useCallback(() => {
    if (window.location.hash === '#/nuevo') {
      invalidateRequest()
      setFlow(previous => ({ ...previous, state: 'intake', routeError: '' }))
    } else window.location.hash = '#/nuevo'
  }, [invalidateRequest])

  return { ...flow, selectCase, analyzeUpload: analyzeUploadFiles, analyzeSelected, cancelAnalysis, retry, showExample, goHome, goToCases, goToNewAnalysis }
}
