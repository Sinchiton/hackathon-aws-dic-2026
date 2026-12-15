import { useEffect, useMemo, useRef, useState } from 'react'
import type { SampleRange } from './viewport'
import type { EcgSection, SectionFocus } from './sections'

const TRACK_START = 4.8
const TRACK_WIDTH = 93.2

function rhythmLabel(section: EcgSection) {
  if (section.rhythmClass === 'longer') return 'Más largo que el promedio'
  if (section.rhythmClass === 'shorter') return 'Más corto que el promedio'
  if (section.rhythmClass === 'typical') return 'Cercano al promedio'
  return 'Sin medición local'
}

const rhythmSymbol = (section: EcgSection) => section.rhythmClass === 'longer' ? '▲' : section.rhythmClass === 'shorter' ? '▼' : section.rhythmClass === 'typical' ? '●' : '○'

function formatDuration(seconds: number) {
  return `${seconds.toLocaleString('es-ES', { minimumFractionDigits: 2, maximumFractionDigits: 2 })} s`
}

function sectionTitle(section: EcgSection) {
  const prefix = section.observation ? 'RR' : 'Ventana'
  const duration = section.observation ? section.rrSeconds ?? section.durationSeconds : section.durationSeconds
  return `${section.label} · ${prefix} ${formatDuration(duration)} · ${rhythmLabel(section)}`
}

export interface SectionStripProps {
  sections: EcgSection[]
  signalLength: number
  selectedSection?: SectionFocus
  onSelectSection: (section: SectionFocus | undefined) => void
  onZoomToSection: (range: SampleRange) => void
}

export function SectionStrip({ sections, signalLength, selectedSection, onSelectSection, onZoomToSection }: SectionStripProps) {
  const selectedId = useMemo(() => selectedSection?.id, [selectedSection])
  const [activeId, setActiveId] = useState<string | undefined>(selectedId)
  const buttonRefs = useRef<Array<HTMLButtonElement | null>>([])
  useEffect(() => setActiveId(selectedId), [selectedId])

  const select = (section: EcgSection) => {
    setActiveId(section.id)
    onSelectSection(section)
    onZoomToSection(section.range)
  }
  const moveByKeyboard = (index: number, event: React.KeyboardEvent<HTMLButtonElement>) => {
    if (!['ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(event.key)) return
    event.preventDefault()
    const nextIndex = event.key === 'Home' ? 0 : event.key === 'End' ? sections.length - 1 : index + (event.key === 'ArrowRight' ? 1 : -1)
    const next = sections[Math.min(sections.length - 1, Math.max(0, nextIndex))]
    if (!next) return
    select(next)
    const nextIndexBounded = sections.indexOf(next)
    if (nextIndexBounded >= 0) buttonRefs.current[nextIndexBounded]?.focus()
  }

  const activeIndex = sections.findIndex(section => section.id === activeId)
  const step = (delta: number) => {
    const next = sections[activeIndex < 0 ? (delta > 0 ? 0 : sections.length - 1) : Math.min(sections.length - 1, Math.max(0, activeIndex + delta))]
    if (next) select(next)
  }
  const maximum = Math.max(1, signalLength - 1)
  const active = sections.find(section => section.id === activeId)
  const position = (sample: number) => Math.min(100, Math.max(0, sample / maximum * 100))
  const activeLeft = active ? TRACK_START + position(active.range.start) * TRACK_WIDTH / 100 : 0
  const activeWidth = active ? Math.max(0.4, (position(active.range.end) - position(active.range.start)) * TRACK_WIDTH / 100) : 0

  return <div className={`section-strip${sections.length > 12 ? ' is-dense' : ''}`} aria-label="Secciones temporales del ECG">
    <div className="section-strip-heading"><span>Secciones</span><span>{sections.length} tramos · seleccione para enfocar</span></div>
    <div className="section-strip-nav">
      <button type="button" onClick={() => step(-1)} disabled={activeIndex <= 0 && activeIndex !== -1}>← Anterior</button>
      <p role="status" aria-live="polite">{active ? `${rhythmSymbol(active)} ${sectionTitle(active)} (${activeIndex + 1} de ${sections.length})` : 'Ningún tramo seleccionado'}</p>
      <button type="button" onClick={() => step(1)} disabled={activeIndex === sections.length - 1}>Siguiente →</button>
    </div>
    <div className="section-strip-track" role="listbox" aria-label="Tramos de la señal">
      {active && <span className="section-strip-selection" aria-hidden="true" style={{ left: `${activeLeft}%`, width: `${activeWidth}%` }} />}
      {sections.map((section, index) => {
        const left = TRACK_START + position(section.range.start) * TRACK_WIDTH / 100
        const width = Math.max(0.45, (position(section.range.end) - position(section.range.start)) * TRACK_WIDTH / 100)
        const color = section.rhythmClass === 'typical'
          ? 'color-mix(in srgb, var(--color-primary) 48%, transparent)'
          : section.rhythmClass === 'longer' || section.rhythmClass === 'shorter'
            ? 'color-mix(in srgb, var(--color-warning) 72%, transparent)'
            : 'transparent'
        return <button
          className={`section-strip-segment${section.id === activeId ? ' is-selected' : ''}${section.rhythmClass === 'unknown' ? ' has-unknown-rhythm' : ''}`}
          key={section.id}
          type="button"
          role="option"
          aria-selected={section.id === activeId}
          aria-label={sectionTitle(section)}
          title={sectionTitle(section)}
          ref={element => { buttonRefs.current[index] = element }}
          style={{ left: `${left}%`, width: `${width}%`, '--section-color': color } as React.CSSProperties}
          onClick={() => select(section)}
          onKeyDown={event => moveByKeyboard(index, event)}
        >
          <span>{section.label.replace(/^Tramo /, "")}</span>
        </button>
      })}
    </div>
    <ul className="section-strip-legend" aria-label="Leyenda de los tramos">
      <li><i className="swatch typical" aria-hidden="true" />● Cercano al promedio: dentro de ±1 desviación estándar del intervalo R-R promedio del registro.</li>
      <li><i className="swatch deviant" aria-hidden="true" />▲▼ Más largo o más corto: se aparta más de 1 desviación estándar del promedio. Es una regla descriptiva, no indica enfermedad.</li>
      <li><i className="swatch unknown" aria-hidden="true" />○ Sin medición local o sin desviación calculable.</li>
      <li><i className="swatch selected" aria-hidden="true" />Contorno: tramo seleccionado.</li>
    </ul>
  </div>
}
