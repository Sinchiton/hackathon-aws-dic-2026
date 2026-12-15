import { useEffect, useRef, useState, type FormEvent, type KeyboardEvent } from 'react'
import { humanizeText } from '../clinicalLanguage'
import type { CaseData, EvidenceItem } from '../types'
import { copilotSuggestions } from './copilotSuggestions'
import { MessageBubble } from './MessageBubble'
import { CHAT_QUESTION_LIMIT, sectionQuestionPrefix, useCopilotThread } from './useCopilotThread'

export interface CopilotThreadProps {
  data: CaseData
  focus?: EvidenceItem
  sectionContext?: string
  onLocate: (item: EvidenceItem) => void
  onViewSource: (sourceId: string) => void
  enabled?: boolean
}

export function CopilotThread({ data, focus, sectionContext, onLocate, onViewSource, enabled = true }: CopilotThreadProps) {
  const [question, setQuestion] = useState('')
  const { state, ask, retry } = useCopilotThread(data, focus, sectionContext)
  const endOfThread = useRef<HTMLDivElement>(null)
  const suggestions = copilotSuggestions(focus, sectionContext)
  const contextPrefix = sectionQuestionPrefix(sectionContext)
  const questionLimit = Math.max(0, CHAT_QUESTION_LIMIT - contextPrefix.length)
  const canAsk = Boolean(data.analysis_token) && enabled
  const overLimit = question.trim().length > questionLimit
  const blockedReason = !data.analysis_token
    ? 'Puedes escribir tu pregunta, pero el envío requiere un análisis con contexto firmado.'
    : overLimit ? `La pregunta supera el límite de ${questionLimit} caracteres: acórtala para enviarla.` : ''

  useEffect(() => {
    endOfThread.current?.scrollIntoView({ behavior: 'smooth', block: 'nearest' })
  }, [state.messages, state.pending])

  const submit = (event?: FormEvent) => {
    event?.preventDefault()
    const trimmed = question.trim()
    if (!canAsk || state.pending || !trimmed || trimmed.length > questionLimit) return
    setQuestion('')
    // El borrador se conserva ante cualquier error: se restaura si el usuario no escribió otra cosa.
    void ask(trimmed).then(ok => { if (!ok) setQuestion(current => current || trimmed) })
  }

  const handleKeyDown = (event: KeyboardEvent<HTMLTextAreaElement>) => {
    if (event.key === 'Enter' && !event.shiftKey) {
      event.preventDefault()
      submit()
    }
  }

  return <section className="copilot-panel copilot-thread" aria-labelledby="copilot-title">
    <div className="section-heading">
      <div><h2 id="copilot-title">Copiloto</h2><p>Responde solo desde los hechos y fuentes de este análisis.</p></div>
      {enabled && <span className="copilot-origin">Amazon Bedrock</span>}
    </div>
    {!enabled && <p className="copilot-disabled" role="status">El copiloto no está habilitado en este despliegue.</p>}
    {enabled && !data.analysis_token && <p className="copilot-empty">Este análisis no tiene un contexto firmado para el copiloto.</p>}
    {enabled && data.analysis_token && sectionContext && <div className="copilot-focus" aria-label="Tramo en foco">
      <span>Tramo en foco</span><strong>{sectionContext}</strong>
    </div>}
    {enabled && data.analysis_token && focus && <div className="copilot-focus" aria-label="Evidencia en foco">
      <span>Evidencia en foco</span><strong>{humanizeText(focus.claim)}</strong><small>{focus.id}</small>
    </div>}
    {canAsk && state.messages.length === 0 && !state.pending && !state.error && <div className="copilot-suggestions">
      <p>{focus || sectionContext ? 'Preguntas sobre este tramo:' : 'Puedes empezar con una pregunta:'}</p>
      {suggestions.map(suggestion => <button type="button" key={suggestion} onClick={() => setQuestion(suggestion)}>{suggestion}</button>)}
    </div>}
    {canAsk && (state.messages.length > 0 || state.pending) && <div className="copilot-thread-log" aria-label="Hilo de conversación">
      {state.messages.map(message => <MessageBubble key={message.id} message={message} data={data} onLocate={onLocate} onViewSource={onViewSource} />)}
      {state.pending && <div className="copilot-thinking" role="status" aria-live="polite"><span aria-hidden="true" />Pensando desde la evidencia verificada…</div>}
      <div ref={endOfThread} />
    </div>}
    {state.error && <div className="copilot-error" role="alert"><p>{state.error}</p><button type="button" className="locator-link" onClick={() => retry()}>Reintentar</button></div>}
    {enabled && <form className="copilot-form" onSubmit={submit}>
      <label htmlFor="copilot-question">Tu pregunta</label>
      <textarea id="copilot-question" value={question} onChange={event => setQuestion(event.target.value)} onKeyDown={handleKeyDown} placeholder="Escribe una pregunta sobre este análisis" aria-describedby="copilot-hint" />
      <div className="copilot-form-footer"><span id="copilot-hint" className={overLimit ? 'copilot-over-limit' : undefined}>{question.length}/{questionLimit} · Enter envía · Shift+Enter nueva línea</span><button className="journey-button primary" type="submit" disabled={!canAsk || !question.trim() || state.pending || overLimit}>Preguntar</button></div>
      {blockedReason && <p className="copilot-blocked" role="status">{blockedReason}</p>}
    </form>}
  </section>
}
