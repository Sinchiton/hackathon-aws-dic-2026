import { describe, expect, it } from 'vitest'
import { downsampleVisible, envelope, panRange, zoomRange, type SampleRange } from './viewport'

describe('medición local del viewport', () => {
  it('mide veinte arrastres/zooms sobre registros de distinto tamaño', () => {
    for (const length of [5634, 18000]) {
      const signal = Array.from({ length }, (_, index) => Math.sin(index / 19) + Math.sin(index / 71) * 0.2)
      let range: SampleRange = { start: 0, end: length - 1 }
      const started = performance.now()
      envelope(signal, 1000)
      for (let operation = 0; operation < 20; operation += 1) {
        range = operation % 2 === 0
          ? panRange(range, (range.end - range.start) * 0.07, length)
          : zoomRange(range, 1.15, (range.start + range.end) / 2, length)
        downsampleVisible(signal, range, 1000)
      }
      const elapsed = performance.now() - started
      console.log(`viewport ${length} muestras · 20 arrastres/zooms: ${elapsed.toFixed(2)} ms`)
      // Cota holgada (valor de ingeniería): detecta regresiones algorítmicas, no mide la latencia de render.
      expect(elapsed).toBeLessThan(250)
    }
  })
})
