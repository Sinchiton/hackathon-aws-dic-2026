# Registro de despliegues

Registro de publicaciones y verificaciones en el stack existente `vitalgraph`. Después de H4 (freeze) solo fixes.

| Fecha y hora de verificación (UTC-5) | Commit | Región | URL web | URL API | Smoke test | Notas |
| --- | --- | --- | --- | --- | --- | --- |
| 2026-12-14 22:12:48 | `82bcc2f` (`164d38f` local) | `us-east-2` | [Demo](https://d3kkbzf1u0jgp3.cloudfront.net/) | [Salud](https://d3kkbzf1u0jgp3.cloudfront.net/api/health) | Frontend y assets, HSTS/CSP, visor, caso ECG y cargas A07042/A03081. A03081 se abstuvo por `insufficient_beats`. Una respuesta de Nova Lite con referencias validadas. | CloudFormation `UPDATE_COMPLETE`. Invalidación `I3Z98867XPHSGUJB3Z3DDHSCOT` completada. La clave, la versión S3 y el SHA-256 de r007 coinciden con [el modelo promovido](SAGEMAKER_PROMOTION.md). |

El árbol de código del commit publicado es idéntico al del candidato local `164d38f`. Solo se sustituyó el correo de los commits inéditos por la dirección `noreply` antes del push.

Antes de la publicación definitiva se verificó el rollback al código y al índice anteriores. El primer smoke de carga normalizó CRLF en el encabezado ECG y el catálogo lo rechazó. Se repitió la publicación con el mismo candidato y la prueba corregida para conservar los bytes de los archivos.

El respaldo local de la publicación conserva la plantilla y los parámetros anteriores, el índice web y su ETag.
Se conservaron el paquete Lambda previo y los assets estáticos que necesita el índice anterior.

El change set modificó la Lambda y su rol IAM existentes, sin altas ni reemplazos. Se verificó que Ohio no tenía
entrenamientos SageMaker en ejecución, endpoints, notebooks o capacidad Bedrock aprovisionada. La Lambda se ejecuta
bajo demanda. Se conservan los buckets, el repositorio ECR de entrenamiento y los logs con retención de tres días.
El chat usa Nova Lite bajo demanda con un máximo de 400 tokens de salida y throttling best effort de 1 petición/s.
Los cargos por uso pueden incluir peticiones, duración, transferencia, ingesta de logs y tokens. El almacenamiento de S3,
ECR y logs puede seguir generando costes mientras se conserven. [Handoff de costes](../handoff/UI_BEDROCK_DEPLOY.md#costes-del-stack-previsto).

## CP05 · 14 de diciembre de 2026

Publicación verificada a las 22:45:04 UTC−6 (23:45:04 Ecuador). La [URL pública](https://d3kkbzf1u0jgp3.cloudfront.net/) sirve la web `c68deab` de `origin/develop` y el backend `9712646` de `origin/feature/cp05-backend`. Primero se actualizó la Lambda existente y después se publicó el índice de la web. CloudFormation terminó en `UPDATE_COMPLETE` y la invalidación `I7JPFLSM1KTZK5U5NG3OVLTC38` terminó.

- El change set modificó solo `ApiFunction.Code`, sin reemplazos. Conservó todos los parámetros con `UsePreviousValue`. La verificación en memoria confirmó que la firma inline `NoEcho` de Lambda se mantuvo.
- Se verificaron la web y sus assets, CSP/HSTS, salud HTTP 200, análisis de catálogo y cargas A07042/A03081. A03081 devolvió `insufficient_beats` y `REACQUIRE_FOR_REVIEW`, con predicción ausente. Una petición v1 devolvió una respuesta real de Nova Lite y referencias del caso.
- Se conservó r007 con la misma clave, SHA-256, ARN de entrenamiento y versión S3 `KttmwCu2182mPnVn59LlCVlYDrty94jk`. El preflight confirmó Free Plan activo, ausencia de endpoints y entrenamientos activos de SageMaker, y ausencia de capacidad aprovisionada en Bedrock y Lambda.
- El respaldo local `cp05-rollback.json` conserva el checksum del paquete anterior y los nombres de parámetros. Los respaldos de plantilla e índice se conservan junto al manifiesto. El procedimiento de rollback reutiliza el paquete anterior, los parámetros vigentes y el índice respaldado. La ruta de restauración quedó preparada para CP05.
- La web mantiene chat v1. El backend ofrece v2 con `explain_level` explícito, validado en loopback con Bedrock real. El smoke de navegador de Sinchi queda como comprobación conjunta. [Auditoría CP05](CP05_BACKEND_AUDIT.md).
