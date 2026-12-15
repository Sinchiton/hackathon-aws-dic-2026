import { useEffect, useState } from 'react'
import { fetchHealth, normalizeCapabilities, type HealthResponse } from './client'

export function useCapabilities() {
  const [health, setHealth] = useState<HealthResponse>()

  useEffect(() => {
    const controller = new AbortController()
    void fetchHealth(controller.signal)
      .then(value => { if (!controller.signal.aborted) setHealth(value) })
      .catch(() => undefined)
    return () => controller.abort()
  }, [])

  return { capabilities: normalizeCapabilities(health), healthProvenance: health?.model_provenance }
}
