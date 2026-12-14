import { useRef, useState, type FormEvent } from 'react'
import { ApiRequestError, askCopilot, type ChatResponse } from '../api/client'
import type { CaseData, EvidenceItem } from '../types'
import { evidenceById, validCopilotIds } from './validation'

const SUGGESTIONS = [
  '¿Por qué se señaló el patrón?', '¿Qué factores contradicen la clasificación?',
  '¿Qué significa esta medición?', '¿Dónde está la evidencia?',
  '¿Qué literatura la contextualiza?', '¿Qué no puede concluir el sistema?',
]

function errorMessage(error: unknown) {
  if (error instanceof ApiRequestError) return error.message
  return error instanceof Error ? error.message : 'No se pudo consultar el copiloto. Podés reintentar.'
}

export function CopilotPanel({ data, onLocate, onViewSource }: {
  data: CaseData
  onLocate: (item: EvidenceItem) => void
  onViewSource: (sourceId: string) => void
}) {
  const [question, setQuestion] = useState('')
  const [answer, setAnswer] = useState<ChatResponse>()
  const [loading, setLoading] = useState(false)
  const [error, setError] = useState('')
  const controller = useRef<AbortController>()

  const submit = async (event?: FormEvent) => {
    event?.preventDefault()
    const trimmed = question.trim()
    if (!trimmed || trimmed.length > 300 || !data.analysis_token) return
    controller.current?.abort()
    const next = new AbortController()
    controller.current = next
    setLoading(true); setError(''); setAnswer(undefined)
    try { setAnswer(await askCopilot(data.analysis_token, trimmed, next.signal)) }
    catch (caught) { if (!next.signal.aborted) setError(errorMessage(caught)) }
    finally { if (!next.signal.aborted) setLoading(false) }
  }

  const ids = answer ? validCopilotIds(answer, data) : undefined
  return <section className="copilot-panel" aria-labelledby="copilot-title">
    <div className="section-heading"><div><h2 id="copilot-title">Copiloto</h2><p>Responde solo desde los hechos y fuentes de este análisis.</p></div><span className="copilot-origin">Amazon Bedrock</span></div>
    {!data.analysis_token && <p className="copilot-empty">Este análisis no tiene un contexto firmado para el copiloto.</p>}
    {!answer && !loading && !error && data.analysis_token && <div className="copilot-suggestions"><p>Podés empezar con una pregunta:</p>{SUGGESTIONS.map(suggestion => <button type="button" key={suggestion} onClick={() => setQuestion(suggestion)}>{suggestion}</button>)}</div>}
    {loading && <div className="copilot-skeleton" role="status" aria-live="polite"><span /><span /><span /></div>}
    {error && <div className="copilot-error" role="alert"><p>{error}</p><button type="button" className="locator-link" onClick={() => void submit()}>Reintentar</button></div>}
    {answer && ids && <div className="copilot-answer">
      {answer.origin === 'bedrock' && <span className="copilot-origin answer-origin">Amazon Bedrock</span>}
      <p>{answer.answer}</p>
      {(ids.evidence.length > 0 || ids.sources.length > 0) && <div className="copilot-chips" aria-label="Referencias de la respuesta">
        {ids.evidence.map(id => { const item = evidenceById(data.evidence, id); return item && <button type="button" key={id} onClick={() => onLocate(item)}>Evidencia {id}</button> })}
        {ids.sources.map(id => <button type="button" key={id} onClick={() => onViewSource(id)}>Fuente {id}</button>)}
      </div>}
      {ids.action && <button type="button" className="journey-button secondary copilot-action" onClick={() => ids.action?.type === 'focus_evidence' ? onLocate(evidenceById(data.evidence, ids.action.id)!) : onViewSource(ids.action!.id)}>{ids.action.type === 'focus_evidence' ? 'Ubicar evidencia sugerida' : 'Abrir fuente sugerida'}</button>}
      {answer.limitations && answer.limitations.length > 0 && <details className="copilot-limitations"><summary>Limitaciones de esta respuesta</summary><ul>{answer.limitations.map(limit => <li key={limit}>{limit}</li>)}</ul></details>}
    </div>}
    <form className="copilot-form" onSubmit={submit}>
      <label htmlFor="copilot-question">Tu pregunta</label>
      <textarea id="copilot-question" maxLength={300} value={question} onChange={event => setQuestion(event.target.value)} placeholder="Escribí una pregunta sobre este análisis" disabled={!data.analysis_token || loading} />
      <div className="copilot-form-footer"><span>{question.length}/300</span><button className="journey-button primary" type="submit" disabled={!data.analysis_token || !question.trim() || loading}>Preguntar</button></div>
    </form>
  </section>
}
