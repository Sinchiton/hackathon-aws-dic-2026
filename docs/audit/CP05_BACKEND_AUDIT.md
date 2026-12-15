# CP05 · Auditoría inicial del backend

## Base y alcance

La auditoría comenzó con `develop` limpio en `a748314`. Checkpoint: ese commit en `origin/develop`. El candidato vigente es `82bcc2f`, con los mismos archivos que `164d38f`. El trabajo está aislado en `feature/cp05-backend`. La web y el modelo desplegados son la referencia, no el handoff anterior.

## Una petición real desde una carga

El 14-dic-2026 a las 22:45:13 de Ecuador se hizo el siguiente recorrido HTTPS contra [la URL pública](https://d3kkbzf1u0jgp3.cloudfront.net/). El sondeo usó los bytes originales del catálogo y no escribió el token en los registros.

| Comando o petición | Salida observada |
| --- | --- |
| `GET /api/health` con `Origin: https://example.invalid` | HTTP 200, `chat: true`, `upload: catalog`. Sin `Access-Control-Allow-Origin` para ese origen. CSP `default-src 'self'; connect-src 'self'; frame-ancestors 'none'`. |
| `GET /api/cases/case-af-clean-1` | HTTP 200, `REVIEW`, 24 intervalos R-R y `analysis_token` de 9.873 bytes. |
| `POST /api/analyze` con el par A07042 | HTTP 200, `upload-89ba4034`, `REVIEW`, 24 intervalos R-R, token de 9.873 bytes y TTL de 900 s. |
| `POST /api/chat` con ese token, `focus_evidence_id=ev-quality` y «¿Qué limita esta medición?» | HTTP 200, `origin=bedrock`, 1.545 ms extremo a extremo, `evidence_ids=["ev-quality"]`, `source_ids=["src-physionet-challenge-2017"]`, acción nula. |
| `GET /api/cases/case-irregular` | HTTP 200, `insufficient_beats`, `REACQUIRE_FOR_REVIEW`, predicción nula y token de 2.943 bytes. |

Texto real de la respuesta de Nova Lite: «Una sola derivación; no se afirma ausencia de onda P porque no fue medida. Sin validación clínica. El score es no calibrado y las contribuciones no son causalidad.» El tiempo incluye red, CloudFront, API Gateway, Lambda y el servicio. El contrato v1 publicado no devuelve tokens de consumo ni permite aislar la latencia de Bedrock de esta muestra.

Ruta observada y contrastada con código: CloudFront `/api/*` → API Gateway HTTP → Lambda `chat.rs` → adaptador Rust `chat_model.rs` → Bedrock Converse → parseo estricto y filtrado de IDs `chat_answer.rs`. El despliegue se recorrió en navegador durante [CP04](DEPLOYS.md); la medición anterior fue una llamada HTTP directa al mismo origen.

`iam get-role-policy` devolvió un único permiso Bedrock `bedrock:InvokeModel` sobre `arn:aws:bedrock:us-east-2::foundation-model/amazon.nova-lite-v1:0`. `bedrock get-foundation-model-availability` devolvió `AVAILABLE / AUTHORIZED / AVAILABLE`. `freetier get-account-plan-state` devolvió `FREE / ACTIVE` y US$139,996121 de crédito visible. El stage conserva 1 req/s y ráfaga 1 para el chat. Es best effort, y la aplicación tiene un bucket distinto de diez solicitudes por minuto **por instancia**. Esta auditoría no hizo una prueba de carga ni midió un límite global. [Converse](https://docs.aws.amazon.com/bedrock/latest/APIReference/API_runtime_Converse.html).

## Causas y decisiones

1. **Firma en upload.** La falta de firma no se reproduce en la API de producción. La carga de catálogo llama a `cases::analyze_record`, igual que los casos públicos. Esa función arma la respuesta y llama a `chat::issue_token`. El token puede estar ausente si el chat está deshabilitado o si los hechos serializados superan el límite; ninguna condición ocurrió con A07042. Con la evidencia disponible no se atribuye el fallo del compositor al backend.
2. **Capacidad del token.** El payload firmado tiene evidencia, calidad, abstención, recomendación, fuentes y modelo. HMAC-SHA256 verifica la firma con `verify_slice`. Es legible por el cliente y no está cifrado. En A07042 el token de 9.873 bytes deja 2.415 bytes hasta el límite de 12 KiB. Los localizadores R-R no forman parte del token v1. Bajo el límite actual no hay margen demostrado para copiar intervalos completos en todos los análisis. La clave de producción solo entra por la configuración de Lambda; la rotación hoy se hace en el mismo stack, invalida tokens previos y exige reanalizar o recargar.
3. **Selección.** La búsqueda por nombre, por historial Git y por contenido versionado no encontró `SINCHI.md` ni el campo `focus_interval` en el frontend o backend actuales. El cliente envía `focus_evidence_id`; el compositor añade texto de contexto del tramo a la pregunta. `deriveSections` usa observaciones `rr_interval` ordenadas por muestra, con `id=observation.id` y etiqueta visual numerada desde uno. Cuando faltan observaciones crea ventanas de respaldo de dos segundos. Los 24 tramos que coinciden con A07042 no constituyen una constante del contrato. Para activar el campo, Sinchi debe confirmar qué conjunto indexa `focus_interval`, base cero o uno, qué valor envía con ventanas de respaldo y qué formato debe devolver la acción de localización. Para investigar el compositor hacen falta el flujo, el caso y el estado de la solicitud en la pestaña Network, sin tokens ni datos identificables.
4. **Etiquetas internas.** `TemplateNarrator` renderizaba los enums por `{:?}` y el target tal cual. El HTTP público dio `RawScore`, `atrial_fibrillation`, `REVIEW` y `REACQUIRE_FOR_REVIEW` dentro de `narrative`. `insufficient_beats` e IDs como `ev-quality` conservan su función estructurada; la plantilla ya verbaliza la razón de abstención.
5. **Fuentes.** Se comprobó la identidad bibliográfica del dataset PhysioNet (DOI 10.13026/d3hm-sf11), de la guía ACC/AHA/ACCP/HRS (10.1016/j.jacc.2023.08.017) y de la guía ESC (10.1093/eurheartj/ehae176). Las dos guías quedan en `identity_verified`; se conservan como cita/enlace y no se adjunta texto al prompt. La publicación [PMC5978770](https://pmc.ncbi.nlm.nih.gov/articles/PMC5978770/) describe el reto o dataset y no valida el modelo ni el registro individual. [Dataset](https://physionet.org/content/challenge-2017/1.0.0/) · [ACC/AHA](https://www.jacc.org/guidelines/atrial-fibrillation) · [ESC](https://academic.oup.com/eurheartj/article/45/36/3314/7738779).
6. **A03081.** Se observaron 5.634 muestras a 300 Hz (18,78 s), picos en 5.118, 5.303 y 5.462 y dos intervalos. La densidad es 0,160 picos/s, con los tres al final. Se mantiene la abstención, sin score ni clasificación. La concentración coincide con la limitación ya reproducida en [la auditoría R](R_PEAK_AUDIT.md); el sondeo no proporciona anotaciones latido a latido.

## Coordinación con Sinchi

El archivo local de coordinación se consultó después del sondeo inicial. Su §5 muestra un selector numérico y su §7 pregunta expresamente si corresponde al índice R-R o a los 24 tramos del visor. El candidato acepta `focus_interval: null`, rechaza un selector numérico con HTTP 400 y filtra las acciones de intervalo. Se puede navegar por `focus_evidence` con un ID firmado. Falta acordar colección, base del índice, comportamiento de ventanas de respaldo y formato del ID de la acción.

Para el problema del compositor, confirmar el caso, si nació de una carga o del catálogo, los pasos de reproducción y el estado y código de la respuesta de red. Compartir solo metadatos, sin tokens ni información identificable.

## Conversación v2 real antes de publicar

El binario local de la API en un runtime Lambda simulado por loopback cargó el par público A07042 con el r007 de SHA-256 `5a084f95325f2d9c034e971bceb63e132e53db43a020ece8bee47490a8ca4b35`. `POST /api/analyze` devolvió HTTP 200 y un token firmado de 10.089 bytes. El adaptador ejecutó cuatro llamadas reales a Converse con `amazon.nova-lite-v1:0` en `us-east-2`, todas HTTP 200 en la API local y con `origin=bedrock`. Los cuatro turnos conservaron el mismo `conversation_id`, con `message_id` distintos.

| Turno | Resultado | Tokens entrada/salida | Latencia API local |
| --- | --- | ---: | ---: |
| ¿Por qué se señaló el patrón? | Variación entre latidos, con evidencia predictiva | 814 / 182 | 1.488 ms |
| ¿Por qué importa esa medición? | Retomó la variación para explicar la identificación de irregularidad | 873 / 67 | 662 ms |
| ¿Qué limita esa interpretación? | Falta de validación clínica y necesidad de revisión humana | 937 / 101 | 944 ms |
| ¿Dónde está la evidencia en foco? | `focus_evidence` para `ev-quality`, ID presente en el análisis | 987 / 56 | 592 ms |

Los ensayos anteriores devolvieron `response_rejected` por cifras en prosa y por una continuación sin objeto JSON. La proyección generativa conserva mediciones cualitativas, y el adaptador serializa las respuestas previas del asistente en el mismo esquema JSON. El contexto distingue las contribuciones de la compuerta de calidad. El servicio entregó los contadores de tokens. La latencia incluye el manejador local y la llamada a Bedrock, sin medir duración o memoria de Lambda en producción.

Las comprobaciones finales de Rust pasaron con 118 pruebas del workspace y tres omitidas por defecto. `cargo test --locked --offline -p vitalgraph-api -- --include-ignored` ejecutó las 41 pruebas del paquete sin fallos u omisiones. Las otras dos omitidas requieren el emulador AWS o datos externos y quedan fuera de este recorrido. El smoke de navegador contra CP05 y la medición de Lambda en el stack corresponden a la integración conjunta.

También pasaron formato, Clippy con warnings como errores, `git diff --check`, el límite de líneas, `gitleaks` y `sam validate --lint` sobre `infra/template.yaml`. La compilación de release produjo un `bootstrap` ELF ARM64 local con SHA-256 `08dd2eb5e6f75522093cdb64d6f628b576009fb623f2b84d951f2534c7ed8823`. El checksum documenta el paquete Lambda local. El checksum del modelo promovido figura en la sección anterior.

## Compatibilidad de entrega con la web v1

Una solicitud con solo `analysis_token`, `question` y `focus_evidence_id` pasó por el binario Rust candidato en loopback y obtuvo HTTP 200 de la ruta v1 con `origin=bedrock` y `suggested_action`. El par público A07042 se cargó byte por byte y obtuvo HTTP 200 con un token firmado de 10.089 bytes. Los límites y la forma v2 siguen activándose con `explain_level`. La web de entrega puede conservar v1.

El r007 original trae `model_id: vitalgraph-logistic-local` como identificador histórico del modelo serializado, asignado por el entrenador Rust que también se ejecutó en el job SageMaker. El token copia ese campo de la predicción. La procedencia de la ejecución de entrenamiento se verifica por separado con ARN del job y SHA-256 de los bytes. Se conserva el identificador en el artefacto original y se ajustan las instrucciones de Bedrock para describir el resultado como un patrón señalado con un puntaje sin calibración.

Sinchi confirmó que «Tramo N» corresponde al ID `obs-rr-(N-1)` en su visor con datos reales. Para la entrega sigue acordado enviar `focus_interval: null` cuando se use el esquema v2. La integración de un selector numérico se deja para después de la entrega.
