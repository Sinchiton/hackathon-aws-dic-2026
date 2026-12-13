import type { Locator } from '../types'

export function parseLocator(value: unknown): Locator {
  if (!value || typeof value !== 'object' || !('kind' in value)) throw new Error('Locator must have a kind')
  const locator = value as Record<string, unknown>
  switch (locator.kind) {
    case 'signal':
      if (typeof locator.channel !== 'string' || !isInteger(locator.start_sample) || !isInteger(locator.end_sample) || typeof locator.sampling_hz !== 'number') throw new Error('Invalid signal locator')
      return value as Locator
    case 'table':
      if (!isInteger(locator.row) || typeof locator.field !== 'string') throw new Error('Invalid table locator')
      return value as Locator
    case 'image':
      if (!isInteger(locator.frame) || !isNumber(locator.x) || !isNumber(locator.y) || !isNumber(locator.w) || !isNumber(locator.h)) throw new Error('Invalid image locator')
      return value as Locator
    case 'text':
      if (!isInteger(locator.start) || !isInteger(locator.end)) throw new Error('Invalid text locator')
      return value as Locator
    case 'time_window':
      if (!isNumber(locator.start) || !isNumber(locator.end)) throw new Error('Invalid time window locator')
      return value as Locator
    default:
      throw new Error('Unknown locator kind')
  }
}

const isNumber = (value: unknown): value is number => typeof value === 'number' && Number.isFinite(value)
const isInteger = (value: unknown): value is number => isNumber(value) && Number.isInteger(value)
