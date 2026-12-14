import type { CaseFixture } from './types'

// IDs permitidos por la API (crates/aws-adapter): positivo=irregular, negativo=regular, ruido=noisy.
export const CASE_IDS = { positive: 'case-irregular', negative: 'case-regular', noise: 'case-noisy' } as const

const source = (id: string, title: string, section: string) => ({
  id, title, url: 'https://physionet.org/content/challenge-2017/1.0.0/', year: 2017,
  section, review_status: 'PENDIENTE', license_reuse_status: 'ODC-BY 1.0; metadata only',
})

const signal = (kind: 'positive' | 'negative' | 'noise') => Array.from({ length: 180 }, (_, i) => {
  const baseline = Math.sin(i / 11) * 0.08
  if (kind === 'noise') return baseline + Math.sin(i * 2.7) * 0.34 + Math.sin(i * 5.1) * 0.12
  const beat = i % (kind === 'positive' ? 43 : 62)
  const qrs = Math.exp(-((beat - 10) ** 2) / 8) * 0.88
  return baseline + qrs - Math.exp(-((beat - 4) ** 2) / 11) * 0.16
})

const makeFixture = (kind: 'positive' | 'negative' | 'noise'): CaseFixture => {
  const abstain = kind === 'noise'
  const loc = (start: number, end: number) => ({ kind: 'signal' as const, channel: 'lead-I', start_sample: start, end_sample: end, sampling_hz: 250 })
  const observations = kind === 'noise' ? [
    { id: 'obs-quality', code: 'signal_quality', value: 'poor', unit: 'grade', quality: 'poor' as const, locator: loc(0, 179) },
  ] : [
    { id: 'obs-rate', code: 'rr_interval', value: kind === 'positive' ? 43 : 62, unit: 'samples', reference_range: 'context only', quality: 'good' as const, locator: loc(kind === 'positive' ? 10 : 10, kind === 'positive' ? 53 : 72) },
    ...Array.from({ length: kind === 'positive' ? 4 : 3 }, (_, index) => {
      const sample = 10 + index * (kind === 'positive' ? 43 : 62)
      return { id: `obs-r-${index}`, code: 'r_peak', value: sample, unit: 'sample', quality: 'good' as const, locator: loc(sample, sample) }
    }),
  ]
  const support = { feature: 'rhythm_regularity', weight: kind === 'positive' ? -1.8 : 1.4, standardized_value: kind === 'positive' ? 1.1 : -0.9, logit: kind === 'positive' ? -1.98 : -1.26 }
  const evidence = kind === 'noise' ? [{ id: 'ev-noise', observation_id: 'obs-quality', locator: loc(0, 179), claim: 'La calidad de señal no permite un score confiable.', direction: 'uncertain' as const, method: 'synthetic_quality_gate@v1', source_ids: ['src-physionet'], limitations: ['No se infiere desde este caso.'] }] : [
    { id: 'ev-support', observation_id: 'obs-rate', locator: loc(10, kind === 'positive' ? 53 : 72), claim: kind === 'positive' ? 'Los intervalos cortos e irregulares van en contra del ritmo de referencia.' : 'Los intervalos más largos y regulares apoyan el ritmo de referencia.', direction: kind === 'positive' ? 'against' as const : 'support' as const, contribution: support, method: 'synthetic_logit_features@v1', source_ids: ['src-physionet'], limitations: ['La contribución es matemática, no causal.'] },
    { id: 'ev-uncertain', locator: loc(0, 179), claim: 'Una sola derivación sintética no establece una conclusión clínica.', direction: 'uncertain' as const, method: 'scope_guard@v1', source_ids: ['src-physionet'], limitations: ['Caso de investigación; sin datos de pacientes ni diagnóstico.'] },
  ]
  return {
    id: CASE_IDS[kind], label: kind === 'positive' ? 'Ritmo irregular' : kind === 'negative' ? 'Ritmo regular' : 'Señal ruidosa',
    summary: kind === 'positive' ? 'Ritmo sintético irregular' : kind === 'negative' ? 'Ritmo sintético regular' : 'Calidad de señal insuficiente',
    exam: { id: `exam-${kind}`, kind: 'ecg', provenance: 'synthetic', schema_version: 'v1', payload_ref: `fixture://${kind}`, modality: { name: 'ECG', leads: ['lead-I'], sampling_hz: 250 } },
    signal: signal(kind), prediction: { model_id: 'vitalgraph-baseline', model_version: 'fixture-v1', target: 'rhythm_pattern', score: kind === 'positive' ? 1.24 : kind === 'negative' ? -1.07 : 0, score_kind: 'raw_score', quality: abstain ? 'poor' : 'good', abstain_reason: abstain ? 'noise' : undefined, features: ['rhythm_regularity'], contributions: abstain ? [] : [support] },
    observations, evidence, sources: [source('src-physionet', 'PhysioNet/CinC Challenge 2017', 'data description')], recommendation: { action: abstain ? 'INDETERMINATE' : kind === 'positive' ? 'REVIEW' : 'ROUTINE_REVIEW', evidence_ids: evidence.map(item => item.id), caveats: ['Human review is required. This interface is for research only.'] },
  }
}

export const FIXTURES: CaseFixture[] = [makeFixture('positive'), makeFixture('negative'), makeFixture('noise')]
