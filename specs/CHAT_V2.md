# Contrato compartido del chat v2

Estado de coordinación CP05. El esquema acordado en VISCA §5 se transcribe aquí para la integración con el mock. Las diferencias con producción y el selector numérico pendiente figuran abajo.

## Solicitud

`POST /api/chat` en el mismo origen HTTPS con `Content-Type: application/json`. El servidor rechaza claves desconocidas.

```json
{
  "analysis_token": "token firmado del análisis",
  "conversation_token": null,
  "question": "¿Qué limita esta medición?",
  "focus_evidence_id": null,
  "focus_interval": null,
  "explain_level": "professional"
}
```

- `analysis_token` procede de un caso público o una carga autorizada. Es opaco para el cliente y caduca a los 15 minutos. Para renovar, volver a solicitar el caso o reanalizar el par si era una carga. El cliente conserva el borrador.
- `conversation_token` nulo inicia una conversación. Para continuar, reenviar el token de la última respuesta junto con el token del mismo análisis. El cliente no envía mensajes anteriores ni define los roles.
- `question` admite hasta 2.000 caracteres Unicode con el límite inicial. El servidor devuelve un error si lo supera. `explain_level` acepta `professional` o `plain`.
- `focus_evidence_id` admite `null` o un ID perteneciente al análisis firmado.
- El esquema compartido reserva `focus_interval` para un número o `null`. El candidato devuelve HTTP 400 para valores numéricos hasta acordar la colección, la base del índice, las ventanas de respaldo y el ID de la acción. Usar `null` para la integración inicial. El contrato publicado actualmente en producción no acepta este campo.

## Respuesta HTTP 200

```json
{
  "message_id": "identificador del turno",
  "analysis_id": "identificador del análisis",
  "conversation_id": "identificador de la conversación",
  "conversation_token": "token firmado",
  "origin": "bedrock",
  "status": "ok",
  "answer": "Respuesta en español neutro.",
  "evidence_ids": [],
  "source_ids": [],
  "limitations": [],
  "suggested_actions": [],
  "usage": { "input_tokens": 0, "output_tokens": 0, "latency_ms": 0 }
}
```

- `origin` admite `bedrock` y `deterministic`. Este último identifica una respuesta producida por código sin generación de Bedrock. `status` admite `ok`, `abstained` y `refused`. El estado del análisis y su abstención conservan la autoridad.
- Las acciones tienen forma `{ "type": "...", "id": "..." }`. El catálogo de tipos es `focus_evidence`, `focus_interval`, `open_source`, `show_measurements`, `show_limitations` y `clear_selection`. El servidor puede devolver un subconjunto o `[]`. La acción de intervalo queda sujeta a la coordinación del selector.
- `show_measurements`, `show_limitations` y `clear_selection` llevan `id: ""`. En v2, las referencias y `open_source` exigen un ID del catálogo firmado vinculado a al menos una evidencia del análisis.
- Los IDs de evidencia y fuente se comprueban contra el análisis firmado. Los localizadores y los valores autorizados proceden de la API. El score del modelo es una magnitud sin calibración clínica.
- El ejemplo de uso incluye ceros ilustrativos. Los contadores de Bedrock se obtienen de Converse cuando están disponibles.

## Errores JSON

Los errores usan `{ "error": "código" }`. El frontend debe ramificar por código.

| HTTP | Código | Disponibilidad |
| --- | --- | --- |
| 400 | `invalid_request` | Producción. JSON inválido, campo desconocido, pregunta vacía o foco inválido. En v1 también cubre el límite de 300 caracteres. |
| 401 | `invalid_token` | Producción. También cubre expiración en v1. En v2 identifica un token de análisis inválido. |
| 413 | `payload_too_large` | Producción. Cuerpo demasiado grande. |
| 415 | `unsupported_media_type` | Producción. Se requiere JSON. |
| 429 | `throttled` | Límite de aplicación. API Gateway también puede devolver 429 con su propio cuerpo. |
| 503 | `chat_unavailable` | Producción. Chat apagado, tiempo de espera o fallo de la invocación. En v1 también cubre salida rechazada. |
| 401 | `token_expired` | v2. Renovar el contexto del análisis. |
| 401 | `invalid_conversation_token` | v2. Firma inválida o conversación perteneciente a otro análisis. |
| 401 | `conversation_expired` | v2. Empezar una conversación nueva. |
| 400 | `question_too_long` | v2. Conservar el borrador y mostrar el límite. |
| 502 | `response_rejected` | v2. Salida del modelo que no pasó la validación. |

## Análisis y compatibilidad

Los campos opcionales previstos para `/api/analyze` y `/api/cases/{id}` son `scope` en cada evidencia (`local`, `global`, `temporal`, `quality`, `predictive`, `scientific`) y `kind` (`dataset`, `method`, `guideline`), `year`, `venue`, `doi`, `url`, `review_status` y `reuse` en cada fuente. Los estados de revisión previstos son `identity_verified`, `content_reviewed`, `relation_verified` y `pending`. Un DOI verificado identifica la fuente y por sí solo no acredita su contenido ni su relación con un caso.

El navegador publicado hoy usa v1 con `analysis_token`, `question` y `focus_evidence_id`, más una sola `suggested_action`. Para pedir la forma v2, enviar `explain_level` explícito con un valor válido. La activación en el frontend depende del smoke conjunto.
