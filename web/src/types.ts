export type Direction = 'support' | 'against' | 'uncertain'
export type Quality = 'good' | 'limited' | 'poor'
export type RecommendationAction = 'REVIEW' | 'ROUTINE_REVIEW' | 'REACQUIRE_FOR_REVIEW' | 'INDETERMINATE'

export type Locator =
  | { kind: 'signal'; channel: string; start_sample: number; end_sample: number; sampling_hz: number }
  | { kind: 'table'; row: number; field: string }
  | { kind: 'image'; frame: number; x: number; y: number; w: number; h: number }
  | { kind: 'text'; start: number; end: number }
  | { kind: 'time_window'; start: number; end: number }

export interface Exam {
  id: string; kind: string; provenance: string; schema_version: string; payload_ref: string
  modality: { name: string; leads: string[]; sampling_hz: number }
}

export interface Observation {
  id: string; code: string; value: number | string; unit: string; reference_range?: string
  quality: Quality; locator: Locator
}

export interface Contribution { feature: string; weight: number; standardized_value: number; logit: number }
export interface Prediction {
  model_id: string; model_version: string; target: string; score: number; score_kind: 'raw_score'
  quality: Quality; abstain_reason?: AbstainReason; features: string[]; contributions: Contribution[]
}

export type AbstainReason = 'noise' | 'missing_variables' | 'out_of_domain' | 'insufficient_beats' | 'error'

export interface Source {
  id: string; title: string; url: string; year: number; section: string
  review_status: string; license_reuse_status: string
}

export interface EvidenceItem {
  id: string; observation_id?: string; locator?: Locator; claim: string; direction: Direction
  contribution?: Contribution; method: string; source_ids: string[]; limitations: string[]
}

export interface Recommendation { action: RecommendationAction; evidence_ids: string[]; caveats: string[] }

export interface ModelProvenance {
  provider: string
  training_job_arn?: string
  artifact_sha256?: string
}

export interface CaseFixture {
  id: string; label: string; summary: string; exam: Exam; signal: number[]; prediction: Prediction
  observations: Observation[]; evidence: EvidenceItem[]; sources: Source[]; recommendation: Recommendation
  narrative?: string
  attribution?: string | null
  source_record?: string | null
  reference_class?: string | null
}

export type CaseData = Omit<CaseFixture, 'label' | 'summary' | 'prediction'> & {
  case_id?: string
  model_provenance?: ModelProvenance
  analysis_token?: string
  label?: string
  summary?: string
  prediction: Prediction | null
  abstain_reason?: AbstainReason | null
  disclaimer?: string
  attribution?: string | null
  source_record?: string | null
  reference_class?: string | null
  narrative?: string
  narrative_source?: 'bedrock' | 'template'
}
