# Handoff: rediseño de UI + chat anclado (para quien despliega)

Estado del candidato CP UI-04: validación local en `develop`; publicación pendiente de autorización.
El modelo r007 ya está promovido según [el registro de SageMaker](../audit/SAGEMAKER_PROMOTION.md).

## Qué cambió

- Web (CP UI-04, Clinical Light): paleta clara en `web/src/styles/tokens.css`, **sin archivos de fuente** (pila del sistema),
  AppShell con nav lateral, inspector de 3 pestañas (Hallazgos/Literatura/Copiloto), visor ECG con barra de 24 tramos, panel de tramo,
  ejemplos cargables (`web/public/samples/`), ficha del modelo con procedencia de SageMaker.
- API: `POST /api/chat` acepta `focus_evidence_id` opcional (validado contra los hechos firmados; 400 `invalid_request` si no existe).
- El tramo seleccionado viaja como **prefijo de la pregunta** (`[Tramo 7 · RR 0,71 s · ...]`), no como hecho firmado.
  Es dato no confiable por diseño; el modelo puede repetirlo. Pendiente futuro: `focus_section` firmado en el token.

## Antes de desplegar

1. Usar `scripts/deploy.ps1` para actualizar el stack existente. El script comprueba los tres parámetros r007
   y verifica el SHA-256 de los bytes en la clave `model/sagemaker/vitalgraph-fa-r007-20261214-183643/model.json`
   antes de actualizar. Pasa los tres parámetros explícitamente a SAM, conserva el objeto y verifica
   `model_provenance` en `/api/health` antes de sincronizar casos y frontend.
2. Bedrock está desactivado por defecto. Si se autoriza habilitarlo, usar el ID exacto del foundation model regional
   en `us-east-2`. La política IAM de la plantilla concede `bedrock:InvokeModel` sobre ese ARN.
3. Para habilitar el chat, pasar también el ID del secreto de firma existente. Antes del smoke test,
   comprobar `capabilities.chat`; sin habilitación la UI muestra "copiloto no habilitado".
4. CSP de CloudFront es `default-src 'self'`: la web ya no carga fuentes ni woff2 (el chequeo anterior quedó obsoleto).
   Verificar tras el deploy que la consola no muestra errores de CSP y que `web/dist` no contiene woff2.
5. Auditar overflow contra la URL pública: `BASE=<url> PW_CHROMIUM=<chrome> node web/e2e/responsive-audit.mjs` (esperado 0 fallos).

## Smoke test del chat (si se autoriza su activación)

```powershell
$b = 'https://d3kkbzf1u0jgp3.cloudfront.net/api'
$case = Invoke-RestMethod "$b/cases/case-af-clean-1"
$body = @{ analysis_token = $case.analysis_token; question = '¿Qué limita esta medición?'; focus_evidence_id = 'ev-quality' } | ConvertTo-Json
Invoke-RestMethod -Method Post -Uri "$b/chat" -ContentType 'application/json' -Body $body
# esperado: origin = bedrock, answer en español, ids validados. Con focus_evidence_id inexistente: 400.
```

Revisar a mano al menos una respuesta con abstención (A03081): no debe dar clase ni porcentaje.
Límites vigentes: chat 1 req/s ráfaga 1, `max_tokens` ≤ 400, timeout 10 s.

## Costes del stack previsto

- Por uso: peticiones y transferencia de CloudFront, peticiones de API Gateway y S3, invocaciones y duración
  de Lambda, e ingesta de logs. Si se habilita Bedrock, se suma el consumo de tokens del chat.
- Persistentes: almacenamiento de objetos S3 (incluidas versiones anteriores en el bucket de datos),
  almacenamiento de logs con retención de tres días y, si se utiliza, el secreto existente de Secrets Manager.
  Contabilizar también cualquier artefacto de entrenamiento que siga almacenado fuera del stack.
- La plantilla de publicación usa Lambda bajo demanda. Carece de endpoint SageMaker, capacidad
  aprovisionada de Lambda, NAT y servidores permanentes. El entrenamiento r007 consta como un job completado.

Quedan para una publicación autorizada las comprobaciones sobre CloudFront/CSP y, si se activa el chat,
la primera respuesta real y su latencia. Registrar el commit y los resultados del smoke test en
[`docs/audit/DEPLOYS.md`](../audit/DEPLOYS.md).
