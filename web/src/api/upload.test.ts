import { describe, expect, it } from 'vitest'
import { estimateAnalyzeBodyBytes, estimateBase64Bytes, validateUploadPair, MAX_ANALYZE_BODY_BYTES } from './upload'

const file = (name: string, size = 10) => ({ name, size }) as File

describe('validación del par de archivos', () => {
  it('exige una cabecera y una señal con extensiones admitidas', () => {
    expect(validateUploadPair([file('registro.csv')])).toContain('Solo se aceptan archivos .hea y .mat.')
    expect(validateUploadPair([file('registro.hea'), file('otro.hea'), file('registro.mat')])).toContain('Elige exactamente un archivo .hea.')
    expect(validateUploadPair([file('registro.hea'), file('registro.mat')])).toEqual([])
  })

  it('rechaza un archivo individual enorme antes de leerlo', () => {
    expect(validateUploadPair([file('a.hea', MAX_ANALYZE_BODY_BYTES + 1), file('b.mat')])).toContain('Un archivo supera el límite de 96 KB.')
  })

  it('estima base64 y rechaza cuerpos mayores a 96 KB', () => {
    expect(estimateBase64Bytes(3)).toBe(4)
    expect(estimateAnalyzeBodyBytes('record 1 300 2000', MAX_ANALYZE_BODY_BYTES)).toBeGreaterThan(MAX_ANALYZE_BODY_BYTES)
    expect(validateUploadPair([file('a.hea'), file('b.mat')], MAX_ANALYZE_BODY_BYTES + 1)).toContain('El cuerpo estimado supera el límite de 96 KB.')
  })
})
