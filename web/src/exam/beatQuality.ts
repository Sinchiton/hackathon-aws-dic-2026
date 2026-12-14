export const MIN_PEAK_DENSITY_PER_SECOND = 0.3
export const LAST_PEAK_WINDOW_SHARE = 0.2

export interface BeatQuality {
  density: number
  lastPeakShare: number
  warn: boolean
  reasons: string[]
}

/** Umbrales de ingeniería para visibilidad de la señal; no son criterios clínicos. */
export function beatQuality(peaks: number[], totalSamples: number, samplingHz: number): BeatQuality {
  const safeSamples = Math.max(0, totalSamples)
  const duration = samplingHz > 0 ? safeSamples / samplingHz : 0
  const density = duration > 0 ? peaks.length / duration : 0
  const lastWindowStart = safeSamples * (1 - LAST_PEAK_WINDOW_SHARE)
  const lastPeakCount = peaks.filter(peak => peak >= lastWindowStart).length
  const lastPeakShare = peaks.length > 0 ? lastPeakCount / peaks.length : 0
  const reasons: string[] = []
  if (density < MIN_PEAK_DENSITY_PER_SECOND) {
    reasons.push('densidad inferior a 0,3 picos/s')
  }
  if (peaks.length > 0 && lastPeakShare === 1) {
    reasons.push('todos los picos están en el último 20 % del registro')
  }
  return { density, lastPeakShare, warn: reasons.length > 0, reasons }
}
