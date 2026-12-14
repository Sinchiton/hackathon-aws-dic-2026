import { useEffect, useRef, useState } from 'react'
import { fetchHealth, normalizeCapabilities, type HealthCapabilities } from './client'

const DISABLED: HealthCapabilities = { chat: false, upload: 'off' }

export function useCapabilities() {
  const [capabilities, setCapabilities] = useState<HealthCapabilities>(DISABLED)
  const [loading, setLoading] = useState(true)
  const requested = useRef(false)

  useEffect(() => {
    if (requested.current) return
    requested.current = true
    const controller = new AbortController()
    void fetchHealth(controller.signal)
      .then(value => setCapabilities(normalizeCapabilities(value)))
      .catch(() => setCapabilities(DISABLED))
      .finally(() => setLoading(false))
    return () => controller.abort()
  }, [])

  return { capabilities, loading }
}
