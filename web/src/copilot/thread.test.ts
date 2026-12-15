import { describe, expect, it } from 'vitest'
import { copilotSuggestions } from './copilotSuggestions'
import { initialThreadState, rememberThread, restoreThread, sectionQuestionPrefix, threadReducer } from './useCopilotThread'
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

  it('conserva el hilo por análisis y no lo mezcla con otro', () => {
    const user = { id: 'u1', role: 'user' as const, text: 'hola' }
    rememberThread('caso-a', { messages: [user], pending: true })
    expect(restoreThread('caso-a')).toEqual({ messages: [user], pending: false })
    expect(restoreThread('caso-b')).toEqual(initialThreadState)
  })

  it('cambia las sugerencias al anclar una evidencia', () => {
    expect(copilotSuggestions().length).toBeGreaterThan(3)
    expect(copilotSuggestions(FIXTURES[0].evidence[0])[0]).toContain('tramo')
  })

  it('usa sugerencias propias y un prefijo acotado al anclar un tramo', () => {
    const context = 'Tramo 7 · RR 0,79 s · +0,09 s sobre el promedio del registro (0,70 s)'
    expect(copilotSuggestions(undefined, context)).toEqual([
      '¿Es este intervalo RR más largo o más corto que el resto del registro?',
      '¿Cómo influye la variabilidad del registro en el resultado?',
      '¿Qué limita interpretar este tramo?',
    ])
    expect(sectionQuestionPrefix(context)).toBe(`[${context}] `)
    expect(sectionQuestionPrefix('x'.repeat(200))).toHaveLength(120)
  })
})
