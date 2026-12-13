import type { CaseData } from './types'

export function sourceAttributionText(data: Pick<CaseData, 'attribution' | 'source_record'>) {
  return data.attribution || data.source_record || 'Datos de ejemplo'
}

export function SourceAttribution({ data }: { data: CaseData }) {
  const attribution = sourceAttributionText(data)
  return <section className="source-attribution" aria-label="Fuente y atribución">
    <p className="eyebrow">Fuente y atribución</p>
    <p>{attribution}</p>
    {data.attribution && data.source_record && data.attribution !== data.source_record && <p>{data.source_record}</p>}
    {data.reference_class && <p><strong>Etiqueta del dataset (solo referencia, no la usa el modelo):</strong> {data.reference_class}</p>}
  </section>
}
