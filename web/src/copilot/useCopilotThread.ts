import { useCallback, useEffect, useReducer, useRef } from 'react'
import { ApiRequestError, askCopilot, type ChatResponse } from '../api/client'
import type { CaseData, EvidenceItem } from '../types'

export type ThreadMessage =
  | { id: string; role: 'user'; text: string }
  | { id: string; role: 'assistant'; response: ChatResponse }

export interface ThreadState {
  messages: ThreadMessage[]
  pending: boolean
  error?: string
  retryQuestion?: string
}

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
  return error instanceof Error ? error.message : 'No se pudo consultar el copiloto. Podés reintentar.'
}

export function useCopilotThread(data: CaseData, focus?: EvidenceItem) {
  const [state, dispatch] = useReducer(threadReducer, initialThreadState)
  const controller = useRef<AbortController>()
  const messageNumber = useRef(0)
  const focusId = focus?.id

  useEffect(() => {
    controller.current?.abort()
    dispatch({ type: 'reset' })
  }, [data.id, focusId])

  const execute = useCallback(async (question: string, appendUser: boolean) => {
    if (!data.analysis_token) return
    controller.current?.abort()
    const next = new AbortController()
    controller.current = next
    const id = () => `copilot-message-${messageNumber.current++}`
    dispatch({
      type: 'start',
      question,
      message: appendUser ? { id: id(), role: 'user', text: question } : undefined,
    })
    try {
      const response = await askCopilot(data.analysis_token, question, next.signal, focusId)
      if (!next.signal.aborted) dispatch({ type: 'success', message: { id: id(), role: 'assistant', response } })
    } catch (error) {
      if (!next.signal.aborted) dispatch({ type: 'failure', question, error: copilotErrorMessage(error) })
    }
  }, [data.analysis_token, focusId])

  const ask = useCallback((question: string) => execute(question, true), [execute])
  const retry = useCallback(() => {
    if (state.retryQuestion) void execute(state.retryQuestion, false)
  }, [execute, state.retryQuestion])

  useEffect(() => () => controller.current?.abort(), [])

  return { state, ask, retry }
}
