import { RESULT_COPY, SCORE_LABEL } from './clinicalLanguage'
import type { CaseData } from './types'

export function RecommendationCard({ data, abstainReason }: {
  data: CaseData
  abstainReason?: string
}) {
  return <section className="score-card">
    <div><p className="eyebrow">Recomendación</p><h2>{RESULT_COPY[data.recommendation.action].action}</h2></div>
    <strong className="score-value" title={SCORE_LABEL}>{abstainReason || !data.prediction ? '—' : data.prediction.score.toFixed(2)}</strong>
  </section>
}
