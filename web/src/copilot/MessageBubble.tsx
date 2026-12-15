import type { ChatResponse } from '../api/client'
import type { CaseData, EvidenceItem } from '../types'
import { evidenceChipLabel, sourceChipLabel } from './referenceLabels'
import { evidenceById, validCopilotIds } from './validation'
import type { ThreadMessage } from './useCopilotThread'

interface MessageBubbleProps {
  message: ThreadMessage
  data: CaseData
  onLocate: (item: EvidenceItem) => void
  onViewSource: (sourceId: string) => void
}

function AssistantMessage({ response, data, onLocate, onViewSource }: {
  response: ChatResponse; data: CaseData; onLocate: (item: EvidenceItem) => void; onViewSource: (sourceId: string) => void
}) {
  const ids = validCopilotIds(response, data)
  const action = ids.action
  const actionItem = action?.type === 'focus_evidence' ? evidenceById(data.evidence, action.id) : undefined
  return <>
    <span className="copilot-origin answer-origin">Amazon Bedrock</span>
    <p>{response.answer}</p>
    {(ids.evidence.length > 0 || ids.sources.length > 0) && <div className="copilot-chips" aria-label="Referencias de la respuesta">
      {ids.evidence.map(id => { const item = evidenceById(data.evidence, id); return item && <button type="button" key={`evidence-${id}`} onClick={() => onLocate(item)} aria-label={`Ubicar evidencia: ${evidenceChipLabel(item, data)}`}>{evidenceChipLabel(item, data)}</button> })}
      {ids.sources.map(id => <button type="button" key={`source-${id}`} onClick={() => onViewSource(id)}>{sourceChipLabel(id, data)}</button>)}
    </div>}
    {action && ((action.type === 'focus_evidence' && actionItem) || action.type === 'open_source') && <button
      type="button" className="journey-button secondary copilot-action"
      onClick={() => action.type === 'focus_evidence' ? onLocate(actionItem!) : onViewSource(action.id)}
    >{action.type === 'focus_evidence' ? 'Ubicar evidencia sugerida' : 'Abrir fuente sugerida'}</button>}
    {response.limitations && response.limitations.length > 0 && <details className="copilot-limitations">
      <summary>Limitaciones de esta respuesta</summary>
      <ul>{response.limitations.map(limit => <li key={limit}>{limit}</li>)}</ul>
    </details>}
  </>
}

export function MessageBubble({ message, data, onLocate, onViewSource }: MessageBubbleProps) {
  const assistant = message.role === 'assistant'
  return <article className={`copilot-message copilot-message-${message.role}`}>
    <div className="copilot-message-label">{assistant ? 'Copiloto' : 'Tú'}</div>
    <div className="copilot-bubble" {...(assistant ? { 'aria-live': 'polite' } : {})}>
      {assistant
        ? <AssistantMessage response={message.response} data={data} onLocate={onLocate} onViewSource={onViewSource} />
        : <>{message.sectionContext && <small className="copilot-message-context">{message.sectionContext}</small>}<p>{message.text}</p></>}
    </div>
  </article>
}
