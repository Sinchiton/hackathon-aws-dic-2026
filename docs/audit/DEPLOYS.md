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

CP05 sigue en el worktree de backend. La publicación registrada arriba sigue vigente. Antes de actualizar el mismo stack quedan el acuerdo del selector y el smoke conjunto con Sinchi. [Auditoría CP05](CP05_BACKEND_AUDIT.md).
