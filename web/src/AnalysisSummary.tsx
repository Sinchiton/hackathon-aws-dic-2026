import type { AbstainReason, CaseData, Quality, RecommendationAction } from './types'

export type AnalysisState = 'review' | 'routine' | 'indeterminate' | 'abstain' | 'error' | 'loading'

export interface AnalysisStateView {
  state: AnalysisState
  title: string
  action: string
  icon: string
  abstention: boolean
}

const actionView: Record<RecommendationAction, AnalysisStateView> = {
  REVIEW: { state: 'review', title: 'Patrón compatible con FA señalado', action: 'Revisión humana del trazado', icon: '!', abstention: false },
  ROUTINE_REVIEW: { state: 'routine', title: 'Patrón no señalado por el modelo', action: 'Revisión de rutina; no descarta enfermedad', icon: '✓', abstention: false },
  INDETERMINATE: { state: 'indeterminate', title: 'Resultado indeterminado', action: 'Revisión humana', icon: '?', abstention: false },
  REACQUIRE_FOR_REVIEW: { state: 'abstain', title: 'Calidad de señal insuficiente: sin conclusión', action: 'Readquirir la señal', icon: '∼', abstention: true },
}

export function mapAnalysisState(data: CaseData, options: { loading?: boolean; source?: 'api' | 'fixture'; fallbackReason?: string } = {}): AnalysisStateView {
  if (options.loading) return { state: 'loading', title: 'Analizando…', action: '—', icon: '…', abstention: false }
  if (options.source === 'fixture' && options.fallbackReason) return { state: 'error', title: 'Servicio no disponible: datos de ejemplo', action: 'Reintentar la conexión', icon: '×', abstention: false }
  const reason = data.prediction?.abstain_reason ?? data.abstain_reason
  if (reason) return { state: 'abstain', title: 'Calidad de señal insuficiente: sin conclusión', action: 'Readquirir la señal', icon: '∼', abstention: true }
  return actionView[data.recommendation.action]
}

export function narrativeOrigin(source: 'bedrock' | 'template') {
  return source === 'bedrock' ? 'Redactada con Amazon Bedrock a partir de las mediciones' : 'Texto determinista a partir de las mediciones'
}

export function abstentionReasonLabel(reason?: AbstainReason | string) {
  if (!reason) return ''
  const labels: Record<string, string> = { noise: 'ruido', missing_variables: 'variables faltantes', out_of_domain: 'fuera de dominio', insufficient_beats: 'latidos insuficientes o incoherentes', error: 'error' }
  return labels[reason] ?? reason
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
  const limitation = view.abstention ? 'La señal no permite emitir una conclusión.' : 'No equivale a un diagnóstico ni descarta patología.'

  return <section className={`section-panel analysis-summary ${view.state}`} aria-live="polite">
    <div className="summary-row">
      <div className="summary-status"><span className="status-icon" aria-hidden="true">{view.icon}</span><div><p className="eyebrow">Qué encontró</p><h1>{view.title}</h1>{reason && view.abstention && <p>Motivo registrado: {abstentionReasonLabel(reason)}.</p>}</div></div>
      <p className="summary-action"><span>Siguiente acción</span><strong>{view.action}</strong></p>
      <p className="summary-quality"><span>Calidad</span><strong>{quality}</strong></p>
      <p className="summary-limit"><span>Limitación esencial</span><strong>{limitation}</strong></p>
    </div>
    {view.state === 'routine' && <p className="summary-note">No detectado no equivale a sano.</p>}
    {data.narrative && view.state !== 'loading' && view.state !== 'error' && <details className="narrative-block"><summary>Explicación automática</summary>{data.narrative_source && <p className="narrative-origin">{narrativeOrigin(data.narrative_source)}</p>}<p>{data.narrative}</p></details>}
    <details className="technical-summary"><summary>Detalle técnico</summary><dl>
      {showScore && <div><dt>RawScore</dt><dd>{data.prediction?.score.toFixed(2)}</dd></div>}
      <div><dt>Acción del contrato</dt><dd>{data.recommendation.action}</dd></div>
      {reason && <div><dt>Abstención</dt><dd>{reason}</dd></div>}
      {data.prediction?.model_id && <div><dt>Modelo</dt><dd>{data.prediction.model_id}</dd></div>}
    </dl></details>
  </section>
}
