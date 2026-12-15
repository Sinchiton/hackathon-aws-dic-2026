import { useEffect, useRef, useState, type FormEvent, type KeyboardEvent } from 'react'
import type { CaseData, EvidenceItem } from '../types'
import { copilotSuggestions } from './copilotSuggestions'
import { MessageBubble } from './MessageBubble'
import { sectionQuestionPrefix, useCopilotThread } from './useCopilotThread'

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
  const questionLimit = Math.max(0, 300 - contextPrefix.length)
  const canAsk = Boolean(data.analysis_token) && enabled

  useEffect(() => {
    endOfThread.current?.scrollIntoView({ behavior: 'smooth', block: 'nearest' })
  }, [state.messages, state.pending])

  const submit = (event?: FormEvent) => {
    event?.preventDefault()
    const trimmed = question.trim()
    if (!canAsk || state.pending || !trimmed || trimmed.length > questionLimit) return
    setQuestion('')
    void ask(trimmed)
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
      <span>Evidencia en foco</span><strong>{focus.claim}</strong><small>{focus.id}</small>
    </div>}
    {canAsk && state.messages.length === 0 && !state.pending && !state.error && <div className="copilot-suggestions">
      <p>{focus || sectionContext ? 'Preguntas sobre este tramo:' : 'Podés empezar con una pregunta:'}</p>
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
      <textarea id="copilot-question" maxLength={questionLimit} value={question} onChange={event => setQuestion(event.target.value)} onKeyDown={handleKeyDown} placeholder="Escribí una pregunta sobre este análisis" disabled={!canAsk || state.pending} />
      <div className="copilot-form-footer"><span>{question.length}/{questionLimit} · Enter envía · Shift+Enter nueva línea</span><button className="journey-button primary" type="submit" disabled={!canAsk || !question.trim() || state.pending}>Preguntar</button></div>
    </form>}
  </section>
}
