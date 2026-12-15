# Handoff: rediseño de UI + chat anclado (para quien despliega)

CP05 está en producción con r007 y Nova Lite bajo demanda. La referencia de publicación es el
[registro de despliegues](../audit/DEPLOYS.md) y el [resultado público de salud](https://d3kkbzf1u0jgp3.cloudfront.net/api/health).
La web entregada conserva chat v1. El smoke de navegador y la activación en la web del contrato v2 requieren coordinación con Sinchi.

## Qué cambió

- Web (CP UI-04, Clinical Light): paleta clara en `web/src/styles/tokens.css`, **sin archivos de fuente** (pila del sistema),
  AppShell con nav lateral, inspector de 3 pestañas (Hallazgos/Literatura/Copiloto), visor ECG con barra de 24 tramos, panel de tramo,
  ejemplos cargables (`web/public/samples/`), ficha del modelo con procedencia de SageMaker.
- API: `POST /api/chat` acepta `focus_evidence_id` opcional (validado contra los hechos firmados; 400 `invalid_request` si no existe).
- El tramo seleccionado viaja como **prefijo de la pregunta** (`[Tramo 7 · RR 0,71 s · ...]`), no como hecho firmado.
  Es dato no confiable por diseño. La semántica del futuro `focus_interval` numérico necesita un acuerdo de interfaz.

## Antes de desplegar

1. Usar `scripts/deploy.ps1` para actualizar el stack existente. El script comprueba los tres parámetros r007
   y verifica el SHA-256 de los bytes en la clave `model/sagemaker/vitalgraph-fa-r007-20261214-183643/model.json`
   antes de actualizar. Pasa los tres parámetros explícitamente a SAM, conserva el objeto y verifica
   `model_provenance` en `/api/health` antes de sincronizar casos y frontend.
2. La configuración vigente usa `amazon.nova-lite-v1:0` en `us-east-2`. El permiso `bedrock:InvokeModel`
   se limita al ARN de ese modelo. Conservar el límite de salida y el throttling documentados.
3. La publicación vigente usó un parámetro `NoEcho` para la firma. El script general contempla un ID de
   Secrets Manager cuando habilita chat. Al preparar el siguiente change set, coordinar cómo se conserva
   la firma y el modo de chat actual. Comprobar `capabilities.chat` antes del smoke.
4. CSP de CloudFront es `default-src 'self'`: la web ya no carga fuentes ni woff2 (el chequeo anterior quedó obsoleto).
   Verificar tras el deploy que la consola no muestra errores de CSP y que `web/dist` no contiene woff2.
5. Auditar overflow contra la URL pública: `BASE=<url> PW_CHROMIUM=<chrome> node web/e2e/responsive-audit.mjs` (esperado 0 fallos).

## Smoke test del chat vigente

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

CloudFront/CSP y el chat v1 se verificaron en la publicación vigente. La [auditoría CP05](../audit/CP05_BACKEND_AUDIT.md)
registra el sondeo real v1 y la secuencia v2 en loopback. Queda por ejecutar el recorrido de navegador de v2 cuando se integre al frontend.
