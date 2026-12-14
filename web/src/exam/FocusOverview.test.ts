import { describe, expect, it } from 'vitest'
import { focusShortcutRange } from './FocusOverview'

describe('atajos de ventana de foco', () => {
  it('centra el atajo sobre la ventana actual y conserva los límites', () => {
    const result = focusShortcutRange({ start: 80, end: 180 }, 2, 1000, 100)
    expect(result).toEqual({ start: 30, end: 230 })
    expect(focusShortcutRange({ start: 0, end: 99 }, 8, 1000, 100)).toEqual({ start: 0, end: 800 })
  })
})
