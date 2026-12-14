export type RendererKind = 'ecg' | 'future'

const RENDERERS: Record<string, RendererKind> = {
  ECG: 'ecg',
  ecg: 'ecg',
  imagen: 'future',
  tabla: 'future',
  texto: 'future',
}

export function rendererForModality(name: string): RendererKind | undefined {
  return RENDERERS[name]
}

export function isImplementedModality(name: string) {
  return rendererForModality(name) === 'ecg'
}
