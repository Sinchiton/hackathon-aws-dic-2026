import type { AbstainReason } from './types'

export const abstentionText: Record<AbstainReason, string> = {
  noise: 'Signal quality is insufficient for a dependable score.',
  missing_variables: 'A required input variable is missing.',
  out_of_domain: 'The input is outside the evaluated domain.',
  error: 'The analysis could not be completed.',
}

export function abstentionMessage(reason: string) {
  return abstentionText[reason as AbstainReason] ?? reason
}

export function AbstentionBanner({ reason }: { reason: AbstainReason | string }) {
  return <div className="abstain-banner" role="alert">
    <span className="alert-icon">!</span>
    <div><strong>Abstention active</strong><p>{abstentionMessage(reason)} No pattern conclusion is presented.</p></div>
    <span className="abstain-action">INDETERMINATE</span>
  </div>
}
