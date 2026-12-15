import { beforeEach, describe, expect, it, vi } from 'vitest'
import { askCopilot, fetchCase, loadCase, mapAnalyzeError, mapChatError } from './client'
import { FIXTURES } from '../fixtures'

describe('case API client', () => {
  beforeEach(() => {
    vi.stubEnv('VITE_API_BASE_URL', 'https://api.example.test')
    vi.restoreAllMocks()
  })

  it('loads an allowed case from the API', async () => {
    vi.stubGlobal('fetch', vi.fn().mockResolvedValue(new Response(JSON.stringify(FIXTURES[0]), { status: 200 })))
    const result = await fetchCase(FIXTURES[0].id)
    expect(result.id).toBe(FIXTURES[0].id)
    expect(fetch).toHaveBeenCalledWith('https://api.example.test/cases/case-irregular', { signal: undefined })
  })

  it('uses the same-origin API base by default', async () => {
    vi.stubEnv('VITE_API_BASE_URL', '')
    vi.stubGlobal('fetch', vi.fn().mockResolvedValue(new Response(JSON.stringify(FIXTURES[0]), { status: 200 })))
    await fetchCase(FIXTURES[0].id)
    expect(fetch).toHaveBeenCalledWith('/api/cases/case-irregular', { signal: undefined })
  })

  it('surfaces a 404 so callers can use the fixture', async () => {
    vi.stubGlobal('fetch', vi.fn().mockResolvedValue(new Response('', { status: 404 })))
    await expect(fetchCase(FIXTURES[0].id)).rejects.toThrow('404')
  })

  it('falls back on network errors and labels the source', async () => {
    vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new Error('offline')))
    const result = await loadCase(FIXTURES[2].id, FIXTURES[2])
    expect(result.source).toBe('fixture')
    expect(result.data.id).toBe('case-noisy')
    if (result.source === 'fixture') expect(result.reason).toBe('offline')
  })

  it('traduce errores del contrato de analyze', () => {
    expect(mapAnalyzeError(413, 'payload_too_large')).toContain('96 KB')
    expect(mapAnalyzeError(422, 'not_in_catalog')).toContain('catálogo')
    expect(mapAnalyzeError(422, 'invalid_record')).toContain('no es válido')
  })

  it('traduce los estados del copiloto', () => {
    expect(mapChatError(401, 'invalid_token')).toContain('expiró')
    expect(mapChatError(503, 'chat_unavailable')).toContain('no está disponible')
    expect(mapChatError(400, 'invalid_request')).not.toMatch(/entre 1 y 300/)
    expect(mapChatError(400, 'question_too_long')).toContain('límite')
    expect(mapChatError(401, 'token_expired')).toContain('contexto')
    expect(mapChatError(401, 'conversation_expired')).toContain('nueva')
    expect(mapChatError(502, 'response_rejected')).toContain('validación')
  })

  it('envía el foco solo cuando la llamada lo recibe', async () => {
    const response = JSON.stringify({ origin: 'bedrock', answer: 'Respuesta' })
    vi.stubGlobal('fetch', vi.fn()
      .mockResolvedValueOnce(new Response(response, { status: 200 }))
      .mockResolvedValueOnce(new Response(response, { status: 200 })))
    await askCopilot('token', 'pregunta')
    expect(fetch).toHaveBeenCalledWith('https://api.example.test/chat', expect.objectContaining({
      body: JSON.stringify({ analysis_token: 'token', question: 'pregunta' }),
    }))

    vi.mocked(fetch).mockClear()
    await askCopilot('token', 'pregunta', undefined, 'ev-quality')
    expect(fetch).toHaveBeenCalledWith('https://api.example.test/chat', expect.objectContaining({
      body: JSON.stringify({ analysis_token: 'token', question: 'pregunta', focus_evidence_id: 'ev-quality' }),
    }))
  })
})
