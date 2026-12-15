import { abstentionCopy } from './clinicalLanguage'
import type { AbstainReason } from './types'

export function abstentionMessage(reason: string) {
  const copy = abstentionCopy(reason)
  return `${copy.label}: no se emite conclusión. ${copy.explanation}`
}

export function AbstentionBanner({ reason }: { reason: AbstainReason | string }) {
  return <div className="abstain-banner" role="alert">
    <span className="alert-icon">!</span><p>{abstentionMessage(reason)}</p>
  </div>
}
