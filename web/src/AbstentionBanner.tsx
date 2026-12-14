import type { AbstainReason } from './types'

export const abstentionText: Record<AbstainReason, string> = {
  noise: 'Calidad de señal insuficiente: no se emite conclusión.',
  missing_variables: 'Falta una variable necesaria: no se emite conclusión.',
  out_of_domain: 'Entrada fuera del dominio evaluado: no se emite conclusión.',
  insufficient_beats: 'Latidos insuficientes o incoherentes: no se emite conclusión.',
  error: 'No se pudo completar el análisis: no se emite conclusión.',
}

export function abstentionMessage(reason: string) {
  return abstentionText[reason as AbstainReason] ?? reason
}

export function AbstentionBanner({ reason }: { reason: AbstainReason | string }) {
  return <div className="abstain-banner" role="alert">
    <span className="alert-icon">!</span><p>{abstentionMessage(reason)}</p>
  </div>
}
