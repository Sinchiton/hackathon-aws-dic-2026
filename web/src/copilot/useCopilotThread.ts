import { useCallback, useEffect, useReducer, useRef } from 'react'
import { ApiRequestError, askCopilot, type ChatResponse } from '../api/client'
import type { CaseData, EvidenceItem } from '../types'

export type ThreadMessage =
  | { id: string; role: 'user'; text: string; sectionContext?: string }
  | { id: string; role: 'assistant'; response: ChatResponse }

export interface ThreadState {
  messages: ThreadMessage[]
  pending: boolean
  error?: string
  retryQuestion?: string
}

export const CHAT_QUESTION_LIMIT = 300 // el servidor (chat.rs) rechaza más; subirlo requiere a Visca
export const initialThreadState: ThreadState = { messages: [], pending: false }

export type ThreadAction =
  | { type: 'start'; question: string; message?: ThreadMessage }
  | { type: 'success'; message: ThreadMessage }
  | { type: 'failure'; question: string; error: string }
  | { type: 'reset' }

export function threadReducer(state: ThreadState, action: ThreadAction): ThreadState {
  if (action.type === 'reset') return initialThreadState
  if (action.type === 'start') return {
    messages: action.message ? [...state.messages, action.message] : state.messages,
    pending: true,
  }
  if (action.type === 'success') return {
    messages: [...state.messages, action.message],
    pending: false,
  }
  return { messages: state.messages, pending: false, error: action.error, retryQuestion: action.question }
}

export function copilotErrorMessage(error: unknown): string {
  if (error instanceof ApiRequestError) return error.message
  return error instanceof Error ? error.message : 'No se pudo consultar el copiloto. Puedes reintentar.'
}

export function sectionQuestionPrefix(sectionContext?: string) {
  if (!sectionContext) return ''
  const prefix = `[${sectionContext}] `
  return prefix.length > 120 ? `${prefix.slice(0, 119)}…` : prefix
}

// Hilo por análisis: sobrevive al cambio de pestaña y de tramo; cada análisis tiene el suyo.
const threadStore = new Map<string, ThreadState>()

export function restoreThread(analysisId: string): ThreadState {
  const stored = threadStore.get(analysisId)
  return stored ? { ...stored, pending: false } : initialThreadState
}

export function rememberThread(analysisId: string, state: ThreadState) {
  threadStore.set(analysisId, state)
}

export function useCopilotThread(data: CaseData, focus?: EvidenceItem, sectionContext?: string) {
  const [state, dispatch] = useReducer(threadReducer, data.id, restoreThread)
  const controller = useRef<AbortController>()
  const messageNumber = useRef(0)
  const focusId = focus?.id
  const prefix = sectionQuestionPrefix(sectionContext)

  useEffect(() => { rememberThread(data.id, state) }, [data.id, state])

  const execute = useCallback(async (question: string, appendUser: boolean): Promise<boolean> => {
    if (!data.analysis_token) return false
    const requestQuestion = `${prefix}${question}`
    controller.current?.abort()
    const next = new AbortController()
    controller.current = next
    const id = () => `copilot-message-${messageNumber.current++}`
    dispatch({
      type: 'start',
      question: requestQuestion,
      message: appendUser ? { id: id(), role: 'user', text: question, sectionContext } : undefined,
    })
    try {
      const response = await askCopilot(data.analysis_token, requestQuestion, next.signal, focusId)
      if (next.signal.aborted) return false
      dispatch({ type: 'success', message: { id: id(), role: 'assistant', response } })
      return true
    } catch (error) {
      if (!next.signal.aborted) dispatch({ type: 'failure', question, error: copilotErrorMessage(error) })
      return false
    }
  }, [data.analysis_token, focusId, prefix, sectionContext])

  const ask = useCallback((question: string) => execute(question, true), [execute])
  const retry = useCallback(() => {
    if (state.retryQuestion) void execute(state.retryQuestion, false)
  }, [execute, state.retryQuestion])

  useEffect(() => () => controller.current?.abort(), [])

  return { state, ask, retry }
}
