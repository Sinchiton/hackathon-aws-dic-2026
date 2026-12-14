import { describe, expect, it } from 'vitest'
import { INSPECTOR_TABS, inspectorTabFromKey } from './InspectorTabs'

describe('InspectorTabs keyboard model', () => {
  it('keeps the two accessible tabs in a roving order', () => {
    expect(INSPECTOR_TABS).toEqual(['findings', 'literature'])
    expect(inspectorTabFromKey('findings', 'ArrowRight')).toBe('literature')
    expect(inspectorTabFromKey('literature', 'ArrowRight')).toBe('findings')
    expect(inspectorTabFromKey('literature', 'ArrowLeft')).toBe('findings')
    expect(inspectorTabFromKey('findings', 'ArrowLeft')).toBe('literature')
  })

  it('supports Home and End and ignores unrelated keys', () => {
    expect(inspectorTabFromKey('literature', 'Home')).toBe('findings')
    expect(inspectorTabFromKey('findings', 'End')).toBe('literature')
    expect(inspectorTabFromKey('findings', 'Tab')).toBeUndefined()
  })
})
