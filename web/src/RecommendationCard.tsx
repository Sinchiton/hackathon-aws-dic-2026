import type { CaseData } from './types'

export function RecommendationCard({ data, abstainReason, disclaimer }: {
  data: CaseData
  abstainReason?: string
  disclaimer: string
}) {
  return <section className="score-card">
    <div><p className="eyebrow">Recommendation</p><h2>{data.recommendation.action}</h2><p>{disclaimer}</p></div>
    <strong className="score-value">{abstainReason || !data.prediction ? '—' : data.prediction.score.toFixed(2)}</strong>
  </section>
}
