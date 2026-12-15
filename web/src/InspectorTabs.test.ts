import { describe, expect, it } from 'vitest'
import type { EvidenceItem } from './types'
import { INSPECTOR_TABS, inspectorPanelKey, inspectorTabFromKey } from './InspectorTabs'

describe('InspectorTabs keyboard model', () => {
  it('keeps the three accessible tabs in a roving order', () => {
    expect(INSPECTOR_TABS).toEqual(['findings', 'literature', 'copilot'])
    expect(inspectorTabFromKey('findings', 'ArrowRight')).toBe('literature')
    expect(inspectorTabFromKey('literature', 'ArrowRight')).toBe('copilot')
    expect(inspectorTabFromKey('copilot', 'ArrowRight')).toBe('findings')
    expect(inspectorTabFromKey('literature', 'ArrowLeft')).toBe('findings')
    expect(inspectorTabFromKey('findings', 'ArrowLeft')).toBe('copilot')
  })

  it('supports Home and End and ignores unrelated keys', () => {
    expect(inspectorTabFromKey('literature', 'Home')).toBe('findings')
    expect(inspectorTabFromKey('findings', 'End')).toBe('copilot')
    expect(inspectorTabFromKey('findings', 'Tab')).toBeUndefined()
  })

  it('cambia la clave del panel entre evidencia, tramo y estado vacío', () => {
    const selected: EvidenceItem = { id: 'ev-7', claim: 'medición', direction: 'uncertain', method: 'test@v1', source_ids: [], limitations: [] }
    expect(inspectorPanelKey()).toBe('empty')
    expect(inspectorPanelKey({ id: 'rr-7', label: 'Tramo 7', range: { start: 1, end: 2 }, rhythmClass: 'typical' })).toBe('rr-7')
    expect(inspectorPanelKey({ id: 'rr-7', label: 'Tramo 7', range: { start: 1, end: 2 }, rhythmClass: 'typical' }, selected)).toBe('ev-7')
  })
})
