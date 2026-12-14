import { useEffect, useMemo, useRef, useState } from 'react'
import type { SampleRange } from './viewport'
import type { EcgSection, SectionFocus } from './sections'

const TRACK_START = 4.8
const TRACK_WIDTH = 93.2

function rhythmLabel(section: EcgSection) {
  if (section.rhythmClass === 'longer') return 'Más largo'
  if (section.rhythmClass === 'shorter') return 'Más corto'
  if (section.rhythmClass === 'typical') return 'Típico'
  return 'Sin medición local'
}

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

  const maximum = Math.max(1, signalLength - 1)
  const active = sections.find(section => section.id === activeId)
  const position = (sample: number) => Math.min(100, Math.max(0, sample / maximum * 100))
  const activeLeft = active ? TRACK_START + position(active.range.start) * TRACK_WIDTH / 100 : 0
  const activeWidth = active ? Math.max(0.4, (position(active.range.end) - position(active.range.start)) * TRACK_WIDTH / 100) : 0

  return <div className="section-strip" aria-label="Secciones temporales del ECG">
    <div className="section-strip-heading"><span>Secciones</span><span>{sections.length} tramos · seleccione para enfocar</span></div>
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
    <div className="section-strip-legend" aria-hidden="true"><span>Típico</span><span>Más largo/corto</span><span>Sin medición</span></div>
  </div>
}
