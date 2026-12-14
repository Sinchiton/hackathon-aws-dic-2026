# Handoff: rediseño de UI + chat anclado (para quien despliega)

Estado: todo en `develop` (sin push al momento de escribir). **No desplegado.** Bedrock real **no se probó**:
el chat se verificó solo con el cliente falso (27 tests de `vitalgraph-api`) y la UI con la API de producción en solo lectura.

## Qué cambió

- Web: paleta sobria (`web/src/styles/tokens.css`), fuentes OFL auto-hospedadas
  (`web/src/assets/fonts/`, licencias en `licenses/`), visor ECG con barra de 24 tramos, panel de tramo,
  ejemplos cargables (`web/public/samples/`), ficha del modelo con procedencia de SageMaker.
- API: `POST /api/chat` acepta `focus_evidence_id` opcional (validado contra los hechos firmados; 400 `invalid_request` si no existe).
- El tramo seleccionado viaja como **prefijo de la pregunta** (`[Tramo 7 · RR 0,71 s · ...]`), no como hecho firmado.
  Es dato no confiable por diseño; el modelo puede repetirlo. Pendiente futuro: `focus_section` firmado en el token.

## Antes de desplegar

1. **Mergear primero la rama de procedencia de SageMaker** (`feature/model-sagemaker-provenance`, sin commit en este repo).
   `/api/health` en producción ya devuelve `model_provenance`; redesplegar `develop` sin ese código lo borraría.
2. `BedrockModelId` habilitado en `us-east-2` (id exacto o inference profile). `infra/template.yaml` ya concede
   `bedrock:InvokeModel` solo a ese modelo y solo si el parámetro no está vacío. Pasar por `aws-cost-guard`.
3. `VITALGRAPH_SIGNING_KEY` (≥ 32 bytes, solo en entorno, nunca en el repo) y `BEDROCK_MODEL_ID` en la Lambda;
   sin ambos `capabilities.chat` queda `false` y la UI muestra "copiloto no habilitado".
4. CSP de CloudFront es `default-src 'self'`: las fuentes salen del mismo origen (`assetsInlineLimit: 0`, sin `data:`).
   Verificar tras el deploy que las `woff2` cargan (pestaña Red / consola sin errores de CSP).

## Smoke test del chat (tras el deploy)

```powershell
$b = 'https://d3kkbzf1u0jgp3.cloudfront.net/api'
$case = Invoke-RestMethod "$b/cases/case-af-clean-1"
$body = @{ analysis_token = $case.analysis_token; question = '¿Qué limita esta medición?'; focus_evidence_id = 'ev-quality' } | ConvertTo-Json
Invoke-RestMethod -Method Post -Uri "$b/chat" -ContentType 'application/json' -Body $body
# esperado: origin = bedrock, answer en español, ids validados. Con focus_evidence_id inexistente: 400.
```

Revisar a mano al menos una respuesta con abstención (A03081): no debe dar clase ni porcentaje.
Límites vigentes: chat 1 req/s ráfaga 1, `max_tokens` ≤ 400, timeout 10 s.

## No verificado

Bedrock real, latencia del chat, fuentes bajo la CSP de CloudFront, `e2e/` de Playwright (usa `pnpm build` y
`cargo lambda watch`; no se corrió). Las capturas de revisión se tomaron con `vite dev` contra la API pública.
