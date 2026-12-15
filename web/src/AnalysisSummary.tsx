import { abstentionCopy, RESULT_COPY, SCORE_LABEL, SCORE_NOTE, humanizeText } from './clinicalLanguage'
import type { AbstainReason, CaseData, Quality, RecommendationAction } from './types'

export type AnalysisState = 'review' | 'routine' | 'indeterminate' | 'abstain' | 'error' | 'loading'

export interface AnalysisStateView {
  state: AnalysisState
  title: string
  explanation: string
  action: string
  limitation: string
  icon: string
  abstention: boolean
}

const ICONS: Record<RecommendationAction, { state: AnalysisState; icon: string; abstention: boolean }> = {
  REVIEW: { state: 'review', icon: '!', abstention: false },
  ROUTINE_REVIEW: { state: 'routine', icon: '✓', abstention: false },
  INDETERMINATE: { state: 'indeterminate', icon: '?', abstention: false },
  REACQUIRE_FOR_REVIEW: { state: 'abstain', icon: '∼', abstention: true },
}

const plain = (state: AnalysisState, title: string, action: string, icon: string): AnalysisStateView =>
  ({ state, title, explanation: '', action, limitation: '', icon, abstention: false })

export function mapAnalysisState(data: CaseData, options: { loading?: boolean; source?: 'api' | 'fixture'; fallbackReason?: string } = {}): AnalysisStateView {
  if (options.loading) return plain('loading', 'Analizando…', '—', '…')
  if (options.source === 'fixture' && options.fallbackReason) return plain('error', 'Servicio no disponible: datos de ejemplo', 'Reintentar la conexión', '×')
  const reason = data.prediction?.abstain_reason ?? data.abstain_reason
  if (reason) {
    const copy = abstentionCopy(reason)
    return { state: 'abstain', title: RESULT_COPY.REACQUIRE_FOR_REVIEW.title, explanation: `${copy.label}. ${copy.explanation}`, action: copy.action, limitation: RESULT_COPY.REACQUIRE_FOR_REVIEW.limitation, icon: '∼', abstention: true }
  }
  const copy = RESULT_COPY[data.recommendation.action]
  return { ...ICONS[data.recommendation.action], title: copy.title, explanation: copy.explanation, action: copy.action, limitation: copy.limitation }
}

export function narrativeOrigin(source: 'bedrock' | 'template') {
  return source === 'bedrock' ? 'Redactada con Amazon Bedrock a partir de las mediciones' : 'Texto determinista a partir de las mediciones'
}

export function abstentionReasonLabel(reason?: AbstainReason | string) {
  return reason ? abstentionCopy(reason).label : ''
}

export function qualityLabel(quality?: Quality | null) {
  if (quality === 'good') return 'Adecuada'
  if (quality === 'limited') return 'Limitada'
  if (quality === 'poor') return 'Baja'
  return 'No disponible'
}

export function AnalysisSummary({ data, loading = false, source, fallbackReason }: { data: CaseData; loading?: boolean; source: 'api' | 'fixture'; fallbackReason: string }) {
  const view = mapAnalysisState(data, { loading, source, fallbackReason })
  const reason = data.prediction?.abstain_reason ?? data.abstain_reason
  const showScore = !view.abstention && view.state !== 'loading' && view.state !== 'error' && Boolean(data.prediction)
  const quality = view.state === 'loading' || view.state === 'error' ? 'No disponible' : qualityLabel(data.prediction?.quality)

  return <section className={`section-panel analysis-summary ${view.state}`} aria-live="polite">
    <div className="summary-row">
      <div className="summary-status"><span className="status-icon" aria-hidden="true">{view.icon}</span><div><p className="eyebrow">Qué encontró</p><h1>{view.title}</h1>{view.explanation && <p>{view.explanation}</p>}</div></div>
      <div className="summary-meta">
        <p className="summary-action"><span>Siguiente acción</span><strong>{view.action}</strong></p>
        <p className="summary-quality"><span>Calidad de la señal</span><strong>{quality}</strong></p>
        {view.limitation && <p className="summary-limit"><span>Limitación esencial</span><strong>{view.limitation}</strong></p>}
      </div>
    </div>
    {view.state === 'routine' && <p className="summary-note">No detectado no equivale a sano.</p>}
    {data.narrative && view.state !== 'loading' && view.state !== 'error' && <details className="narrative-block"><summary>Explicación automática</summary>{data.narrative_source && <p className="narrative-origin">{narrativeOrigin(data.narrative_source)}</p>}<p>{humanizeText(data.narrative)}</p></details>}
    <details className="technical-summary"><summary>Detalle técnico</summary><dl>
      {showScore && <div><dt>{SCORE_LABEL}</dt><dd>{data.prediction?.score.toFixed(2)} <small>{SCORE_NOTE}</small></dd></div>}
      <div><dt>Acción del contrato</dt><dd>{data.recommendation.action}</dd></div>
      {reason && <div><dt>Abstención</dt><dd>{reason}</dd></div>}
      {data.prediction?.model_id && <div><dt>Modelo</dt><dd>{data.prediction.model_id}</dd></div>}
    </dl></details>
  </section>
}
