# Gaps del emulador

Servicio | Operacion | Esperado (doc AWS) | Observado | Workaround
--- | --- | --- | --- | ---

## Para qué NO sirve el emulador (verificado leyendo `aws-emulator-main/`, 2026-12-13)

- **No estima costo, latencia ni cuotas.** Es un emulador de APIs en memoria: no factura, no reproduce cold start, throttling real, cuotas
  (p. ej. `ml.m5.xlarge` = 0) ni tiempos de Bedrock/SageMaker. Sus servicios `pricing`/`budgets`/`billing` devuelven datos **almacenados**, no precios vigentes.
- **No es para probar seguridad ni producción** (lo dice su README). CloudFront, IAM y CSP/CORS reales solo se verifican en AWS.
- Fidelidad parcial: ~3.700 issues abiertas (p. ej. `lambda-invoke-refuses-every-real-invocation-with-notimplemented`, SageMaker bloqueado por
  servicios vecinos, CloudFront acepta configuraciones que AWS rechaza).
- No se instaló aquí: el build desde fuente pide ~100 GB en Linux y no hay Docker; WSL Debian existe pero sin disco suficiente.
- Para estimar costo: calculadora de AWS + Billing/Budgets reales (`docs/audit/COSTS.md`); para latencia: medir p50/p95 en AWS real tras el deploy.
- Sí sirve para validar que el **código** llama bien al SDK (S3 `GetObject`, Bedrock `Converse`) y maneja errores, sin cuenta ni costo.
