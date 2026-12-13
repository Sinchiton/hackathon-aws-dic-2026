import type { CaseData, RecommendationAction } from './types'

const actionLabels: Record<RecommendationAction, string> = {
  REVIEW: 'Revisar', ROUTINE_REVIEW: 'Revisión de rutina',
  REACQUIRE_FOR_REVIEW: 'Readquirir la señal', INDETERMINATE: 'Indeterminado',
}

export function RecommendationCard({ data, abstainReason }: {
  data: CaseData
  abstainReason?: string
}) {
  return <section className="score-card">
    <div><p className="eyebrow">Recomendación</p><h2>{actionLabels[data.recommendation.action]}</h2></div>
    <strong className="score-value">{abstainReason || !data.prediction ? '—' : data.prediction.score.toFixed(2)}</strong>
  </section>
}
