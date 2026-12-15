export const MAX_ANALYZE_BODY_BYTES = 96 * 1024

export interface HeaderMetadata {
  samplingHz?: number
  durationSeconds?: number
}

export interface UploadSummary {
  hea?: File
  mat?: File
  heaText?: string
  matBase64?: string
  bodyBytes: number
  header: HeaderMetadata
  errors: string[]
}

const extension = (name: string) => name.toLowerCase().split('.').pop() ?? ''
const encoder = () => new TextEncoder()

export function estimateBase64Bytes(byteLength: number) {
  return Math.ceil(byteLength / 3) * 4
}

export function estimateAnalyzeBodyBytes(heaText: string, matByteLength: number) {
  return encoder().encode(JSON.stringify({ hea: heaText, mat_b64: 'x'.repeat(estimateBase64Bytes(matByteLength)) })).length
}

export function analyzeBodyBytes(heaText: string, matBase64: string) {
  return encoder().encode(JSON.stringify({ hea: heaText, mat_b64: matBase64 })).length
}

export function validateUploadPair(files: Array<Pick<File, 'name' | 'size'>>, bodyBytes?: number) {
  const errors: string[] = []
  const hea = files.filter(file => extension(file.name) === 'hea')
  const mat = files.filter(file => extension(file.name) === 'mat')
  const other = files.filter(file => !['hea', 'mat'].includes(extension(file.name)))
  if (hea.length !== 1) errors.push('Elige exactamente un archivo .hea.')
  if (mat.length !== 1) errors.push('Elige exactamente un archivo .mat.')
  if (other.length > 0) errors.push('Solo se aceptan archivos .hea y .mat.')
  // Se rechaza antes de leer el archivo: un .hea/.mat enorme no debe colgar el navegador.
  if (files.some(file => file.size > MAX_ANALYZE_BODY_BYTES)) errors.push('Un archivo supera el límite de 96 KB.')
  if (bodyBytes !== undefined && bodyBytes > MAX_ANALYZE_BODY_BYTES) {
    errors.push('El cuerpo estimado supera el límite de 96 KB.')
  }
  return errors
}

function bytesToBase64(bytes: ArrayBuffer) {
  const values = new Uint8Array(bytes)
  let binary = ''
  const chunkSize = 0x8000
  for (let offset = 0; offset < values.length; offset += chunkSize) {
    binary += String.fromCharCode(...values.subarray(offset, offset + chunkSize))
  }
  return btoa(binary)
}

function parseHeader(heaText: string): HeaderMetadata {
  const firstLine = heaText.split(/\r?\n/, 1)[0] ?? ''
  const fields = firstLine.trim().split(/\s+/)
  const samplingHz = fields.length > 2 ? Number.parseFloat(fields[2].split('/')[0]) : undefined
  const sampleCount = fields.length > 3 ? Number.parseInt(fields[3], 10) : NaN
  const validSamplingHz = Number.isFinite(samplingHz) ? samplingHz : undefined
  return {
    samplingHz: validSamplingHz,
    durationSeconds: validSamplingHz !== undefined && Number.isFinite(sampleCount) && validSamplingHz > 0
      ? sampleCount / validSamplingHz : undefined,
  }
}

export async function inspectUploadPair(input: File[] | FileList): Promise<UploadSummary> {
  const files = Array.from(input)
  const hea = files.find(file => extension(file.name) === 'hea')
  const mat = files.find(file => extension(file.name) === 'mat')
  const preliminary = validateUploadPair(files)
  if (!hea || !mat || preliminary.length > 0) {
    return { hea, mat, bodyBytes: 0, header: {}, errors: preliminary }
  }
  const heaText = await hea.text()
  const bodyBytes = estimateAnalyzeBodyBytes(heaText, mat.size)
  const errors = validateUploadPair(files, bodyBytes)
  if (errors.length > 0) return { hea, mat, heaText, bodyBytes, header: parseHeader(heaText), errors }
  const matBase64 = bytesToBase64(await mat.arrayBuffer())
  const exactBodyBytes = analyzeBodyBytes(heaText, matBase64)
  return { hea, mat, heaText, matBase64, bodyBytes: exactBodyBytes, header: parseHeader(heaText), errors: validateUploadPair(files, exactBodyBytes) }
}

export function fileExtension(name: string) {
  return extension(name)
}
