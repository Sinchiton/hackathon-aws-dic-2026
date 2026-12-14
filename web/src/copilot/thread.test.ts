import { describe, expect, it } from 'vitest'
import { copilotSuggestions } from './copilotSuggestions'
import { initialThreadState, threadReducer } from './useCopilotThread'
import { FIXTURES } from '../fixtures'

describe('hilo del copiloto', () => {
  it('separa mensajes de usuario y respuesta sin historial implícito', () => {
    const user = { id: 'user-1', role: 'user' as const, text: '¿Qué pasó?' }
    const assistant = { id: 'answer-1', role: 'assistant' as const, response: { origin: 'bedrock', answer: 'Revisión humana.', evidence_ids: [] } }
    const asking = threadReducer(initialThreadState, { type: 'start', question: user.text, message: user })
    const answered = threadReducer(asking, { type: 'success', message: assistant })
    expect(answered.messages).toEqual([user, assistant])
    expect(answered.pending).toBe(false)
  })

  it('cambia las sugerencias al anclar una evidencia', () => {
    expect(copilotSuggestions().length).toBeGreaterThan(3)
    expect(copilotSuggestions(FIXTURES[0].evidence[0])[0]).toContain('tramo')
  })
})
