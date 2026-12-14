# Contrato de API — Fase 2 (v0.1, 2026-12-13)

Contrato acordado **antes** de tocar API y web. Cambia solo con aviso a las dos partes (backend y frontend) y al compañero de AWS (rutas en `infra/template.yaml`).
Base: todas las rutas bajo `/api` (mismo origen vía CloudFront). Errores: JSON `{ "error": "<codigo>" }` genérico, sin detalles internos.

## GET /api/health

```json
{ "status": "ok", "disclaimer": "...", "capabilities": { "chat": false, "upload": "catalog" } }
```

`chat`: `true` solo si Bedrock está configurado y la clave de firma existe. `upload`: `"catalog"` (solo pares del catálogo público), `"open"` (pruebas locales) o `"off"`.
La web **decide qué mostrar** con esto; un campo ausente equivale a `chat:false, upload:"off"` (no se simula nada).

## GET /api/cases/{id}  (ya existe; se amplía)

Respuesta actual + `analysis_token` (string, ver abajo). `AbstainReason` suma `insufficient_beats` (latidos insuficientes o incoherentes: sin clase, sin puntaje, sin porcentaje).
`ALLOWED_CASE_IDS` pasa de 3 a 10 (los 3 actuales + 7 nuevos, ver `docs/audit/DEMO_CASES.md`).

## POST /api/analyze

Request (`Content-Type: application/json`, cuerpo **≤ 96 KB**): `{ "hea": "<texto del .hea>", "mat_b64": "<base64 del .mat>" }`.
Dominio aceptado hoy: 1 derivación, 300 Hz, int16, 9–66 s (≤ 20.000 muestras), ganancia > 0. Modo `catalog`: el SHA-256 del par (`hea` UTF-8 + bytes del `.mat`) debe figurar en `data/catalog/public_records.json`.
Respuesta 200: igual que `GET /cases/{id}` con `id` = `upload-<8 hex del sha256>`; no devuelve el nombre del registro del `.hea`; atribución del catálogo.

| HTTP | `error` | Cuándo |
| --- | --- | --- |
| 400 | `invalid_request` | JSON inválido, base64 inválido, campos ausentes |
| 404 | `not_found` | ruta o `upload:"off"` |
| 405 | `method_not_allowed` | método distinto |
| 413 | `payload_too_large` | cuerpo > 96 KB |
| 415 | `unsupported_media_type` | `Content-Type` distinto de `application/json` |
| 422 | `invalid_record` | cabecera/`.mat` inválidos, frecuencia ≠ 300, duración fuera de rango, conteos incoherentes |
| 422 | `not_in_catalog` | modo `catalog` y hash desconocido |

No se persiste ni se registra el contenido de los archivos.

## POST /api/chat

Request: `{ "analysis_token": "<token>", "question": "<≤ 300 caracteres>" }`. El cliente **no** aporta cifras ni hechos.
Respuesta 200:

```json
{ "origin": "bedrock", "answer": "...", "evidence_ids": ["ev-..."], "source_ids": ["..."],
  "limitations": ["..."], "suggested_action": { "type": "focus_evidence", "id": "ev-..." } }
```

`suggested_action` es `null` o `{ "type": "focus_evidence" | "open_source", "id": "<id validado>" }`. Los ids inválidos se descartan en el servidor.
Errores: 400 `invalid_request` (pregunta vacía/larga), 401 `invalid_token` (firma o expiración), 429 `throttled`, 503 `chat_unavailable` (sin Bedrock, error o timeout de AWS, JSON no válido del modelo). Nunca se devuelve texto de plantilla etiquetado como generativo.

## analysis_token

`v1.<b64url(payload)>.<b64url(hmac_sha256)>`; payload JSON: `{ case_id, issued_at, expires_at (≈15 min), facts }` con los hechos que construyó el servidor (ids, valores, unidades, contribuciones +/−, calidad, limitaciones, ids de fuentes).
Clave de firma: variable de entorno/secreto del despliegue (nunca en el repo). Sin clave ⇒ no se emite token y `chat:false`.

## Reservado (M5, no implementar antes)

`prediction.probability?: { value: number, kind: "calibrated_platt", calibration_version: string }`. La web solo muestra porcentaje si el campo existe y no hay abstención ni aviso de integridad.
