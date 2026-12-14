# Handoff AWS — VitalGraph AI (14-dic-2026)

Para quien despliega. Código en `main` = `develop` hasta el tag `h7-fase2` (`9e20ede`); leé este archivo desde `develop`, que es el que se mantiene.
Esta máquina **no tiene credenciales AWS**: nada de lo de abajo está verificado contra AWS real. **Plazo duro: 14-dic 23:59 (UTC-6).** Sin pasar al Paid plan sin autorización; objetivo US$0, tope absoluto ~US$10.

## Qué hace cada servicio (no confundir)

| Servicio | Rol |
| --- | --- |
| SageMaker | **Entrena** el modelo de FA y deja el artefacto. No se llama por consulta. |
| Lambda Rust | **Infiere** (RR, puntaje, compuerta de integridad) y **arma evidencias**. |
| Bedrock (Converse) | **Conversa** sobre hechos ya calculados (copiloto). No calcula ni cambia resultados. |

## Rutas de la API (ya implementadas; contrato en `docs/design/API_FASE2.md`)

| Ruta | Qué hace |
| --- | --- |
| `GET /api/health` | `{status, disclaimer, capabilities:{chat, upload}}`. La web decide qué mostrar con esto. |
| `GET /api/cases/{id}` | 10 casos permitidos (`data/cases/*.json`). Con chat habilitado devuelve `analysis_token`. |
| `POST /api/analyze` | `{hea, mat_b64}`, cuerpo ≤ 96 KB. Modo `catalog`: solo pares cuyo SHA-256 está en el catálogo (embebido en el binario). |
| `POST /api/chat` | `{analysis_token, question}`. Bedrock Converse, `max_tokens` ≤ 400. |

## BLOQUEOS en infra (sin esto no funciona; verificados leyendo `infra/template.yaml` y `scripts/deploy.ps1`)

1. **CloudFront bloquea POST.** `CacheBehaviors` de `/api/*` tiene `AllowedMethods: [GET, HEAD, OPTIONS]`. Para que pasen `/analyze` y `/chat` tiene que ser el juego completo `[GET, HEAD, OPTIONS, PUT, POST, PATCH, DELETE]` (CloudFront no permite habilitar solo POST). La API sigue respondiendo 405 a lo que no corresponde.
2. **Faltan las rutas POST** en el `HttpApi` (hoy solo `GET /api/cases/{id}` y `GET /api/health`). Agregar `POST /api/analyze` y `POST /api/chat`.
3. **Timeout de la Lambda = 10 s** (`Globals.Function.Timeout`) y el chat usa hasta 12 s (10 s de llamada a Bedrock). Subirlo a **15 s** (el máximo de integración de HTTP API es 30 s). Throttling bajo en `POST /api/chat`.
4. `scripts/deploy.ps1` línea 65: el smoke test espera `POST /api/cases/...` ⇒ 403/405; sigue valiendo, pero agregá los smoke tests de abajo.

`feature/aws-deploy-guards` (`da42fa4`, tuya) toca `template.yaml`, `deploy.ps1` y `teardown.ps1`; `develop` no modificó `infra/` ni `scripts/`, así que partí de esa rama y aplicá lo de arriba encima, sin conflictos.

## Variables de entorno de la Lambda

| Variable | Qué es | Si falta |
| --- | --- | --- |
| `VITALGRAPH_CASES_BUCKET`, `VITALGRAPH_ARTIFACT_KEY` | S3 con `cases/` y el modelo (ya existen) | no arranca |
| `VITALGRAPH_UPLOAD_MODE` | `catalog` (por defecto) · `off` · `open` (**solo local, nunca en la URL pública**) | `catalog` |
| `VITALGRAPH_SIGNING_KEY` | clave HMAC del `analysis_token`, **≥ 32 bytes**, secreto por despliegue, **nunca en el repo** | `chat:false`, sin token |
| `BEDROCK_MODEL_ID` | id exacto de un modelo que soporte **Converse** | `chat:false`, narración con plantilla |
| `BEDROCK_CHAT_MAX_TOKENS` | tope de tokens del chat (se recorta a 400) | 400 |
| `BEDROCK_MAX_TOKENS` | tope de la narración de `/cases` | 300 |

El chat se habilita solo si hay **clave ≥ 32 bytes Y modelo**. Generar la clave en PowerShell 5.1:
`$b = New-Object byte[] 48; [Security.Cryptography.RandomNumberGenerator]::Create().GetBytes($b); [Convert]::ToBase64String($b)`
y pasarla como parámetro SAM `NoEcho` (o secreto); no la peguen en el chat ni en un commit. Rotarla invalida los tokens vigentes (duran 15 min): inocuo.

## Qué subir a S3

- `data/cases/` completo con `aws s3 sync ... --delete` (ahora son **10** archivos; `deploy.ps1` ya sincroniza el directorio entero).
- `artifacts/model.json` (SHA-256 del archivo: `d5d04122575e263b…`; el campo `checksum` interno empieza con `86a376ee…` y el loader lo verifica al arrancar).
- El catálogo de la subida **no va a S3**: está embebido en el binario (`data/catalog/public_records.json`). La web incluye los 5 pares de ejemplo en `web/public/samples/` (salen en el `dist` del build).

## Bedrock

Modelo ligero (id exacto con `aws bedrock list-foundation-models`), con **acceso al modelo habilitado** en la consola de la región. Permiso mínimo de la Lambda: `bedrock:InvokeModel` solo sobre ese modelo (`foundation-model/<id>` e `inference-profile/*<id>`; el template ya los tiene para la narración). Si el modelo exige perfil de inferencia, usar su id. Que no falle por permisos ni región: **no se probó nunca contra Bedrock real**.

## Smoke tests sobre la URL pública (pegar resultados en `docs/audit/DEPLOYS.md`)

```powershell
$web = "https://<dominio>.cloudfront.net"
curl.exe -sS "$web/api/health"                         # capabilities: chat true/false, upload "catalog"
curl.exe -s -o NUL -w "%{http_code}`n" "$web/api/cases/case-unknown"          # 404
curl.exe -s -o NUL -w "%{http_code}`n" "$web/api/analyze"                      # 405 (GET)
# subida: par de ejemplo del catálogo
$b = @{ hea = (Get-Content -Raw web\public\samples\A07042.hea); mat_b64 = [Convert]::ToBase64String([IO.File]::ReadAllBytes("web\public\samples\A07042.mat")) } | ConvertTo-Json -Compress
Set-Content body.json $b -Encoding ascii
curl.exe -sS -X POST -H "Content-Type: application/json" --data-binary "@body.json" "$web/api/analyze"
```

Esperado en `/analyze` con A07042: 200, `case_id` `upload-89ba4034`, patrón compatible con FA, puntaje ≈ 0,84, ~25 picos R. Con `A03081`: 200 con `abstain_reason: insufficient_beats` y sin predicción. Con un byte alterado: 422 `not_in_catalog`. Sin `Content-Type: application/json`: 415.
Chat (si `chat:true`): `GET /api/cases/case-af-clean-1` trae `analysis_token`; `POST /api/chat` con `{"analysis_token":"…","question":"¿Qué no puede concluir el sistema?"}` ⇒ 200 con `origin:"bedrock"`, o 503 `chat_unavailable` si Bedrock falla (**eso también es un resultado válido y hay que reportarlo**).

## Evidencia que tienen que traerme (la UI y el video no afirman nada que falte acá)

1. **Training Job de SageMaker completado**: ARN, estado final, instancia, duración, URI S3 del artefacto, SHA-256, procedencia (entrada = `features.csv` del pipeline Rust o contenedor propio), costo. Sin endpoint permanente. Hoy la UI dice "entrenamiento local" y así seguirá hasta que exista el job.
2. **Una invocación real de Bedrock Converse**: región, id exacto del modelo, tokens de entrada/salida, latencia.
3. **URL pública** + salida de los smoke tests de arriba.
4. **Permisos y límites**: rol de Lambda, throttling por ruta, concurrencia reservada (si la cuenta Free la permite), alarma de presupuesto US$5 y US$10.

## Si cambian el modelo

Si el job de SageMaker produce un `model.json` distinto, **avisame antes de desplegarlo**: cambian los puntajes (A07042 ≈ 0,84, umbral 0,753), los e2e del repo y los números del video. El loader rechaza un artefacto con checksum inválido.

## No hacer

Pasar al Paid plan; dejar un endpoint de SageMaker encendido; `VITALGRAPH_UPLOAD_MODE=open` en la URL pública; commitear claves o `.env`; tocar `aws-emulator-main/`.
