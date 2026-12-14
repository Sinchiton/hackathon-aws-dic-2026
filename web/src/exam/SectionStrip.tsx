import { useEffect, useMemo, useRef, useState } from 'react'
import type { EvidenceItem } from '../types'
import type { SampleRange } from './viewport'
import type { EcgSection } from './sections'

const TRACK_START = 4.8
const TRACK_WIDTH = 93.2

function directionLabel(section: EcgSection) {
  if (section.direction === 'support') return 'A favor'
  if (section.direction === 'against') return 'En contra'
  if (section.direction === 'uncertain') return 'Incierta'
  return 'Sin evidencia'
}

function formatDuration(seconds: number) {
  return `${seconds.toLocaleString('es-ES', { minimumFractionDigits: 2, maximumFractionDigits: 2 })} s`
}

function sectionTitle(section: EcgSection) {
  const prefix = section.observation ? 'RR' : 'Ventana'
  return `${section.label} · ${prefix} ${formatDuration(section.durationSeconds)} · ${directionLabel(section)}`
}

export interface SectionStripProps {
  sections: EcgSection[]
  signalLength: number
  selected?: EvidenceItem
  onSelectSection: (evidence: EvidenceItem | undefined) => void
  onZoomToSection: (range: SampleRange) => void
}

export function SectionStrip({ sections, signalLength, selected, onSelectSection, onZoomToSection }: SectionStripProps) {
  const selectedId = useMemo(() => {
    if (!selected) return undefined
    return sections.find(section => section.evidence?.id === selected.id || Boolean(selected.observation_id) && section.observation?.id === selected.observation_id)?.id
  }, [sections, selected])
  const [activeId, setActiveId] = useState<string | undefined>(selectedId)
  const buttonRefs = useRef<Array<HTMLButtonElement | null>>([])
  useEffect(() => setActiveId(selectedId), [selectedId])

  const select = (section: EcgSection) => {
    setActiveId(section.id)
    onSelectSection(section.evidence)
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
        const color = section.direction === 'support' ? 'var(--color-primary)' : section.direction === 'against' ? 'var(--color-against-fill)' : section.direction === 'uncertain' ? 'var(--color-warning)' : 'transparent'
        return <button
          className={`section-strip-segment${section.id === activeId ? ' is-selected' : ''}${!section.direction ? ' has-no-evidence' : ''}`}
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
          <span>{section.label}</span>
        </button>
      })}
    </div>
    <div className="section-strip-legend" aria-hidden="true"><span>A favor</span><span>En contra</span><span>Incierta</span><span>Sin evidencia</span></div>
  </div>
}
