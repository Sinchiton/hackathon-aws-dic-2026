# Seguimiento de costos y crédito

Presupuesto: **objetivo US$0**; máximo absoluto ~US$10 entre los dos, último recurso.
Sin créditos de la hackathon. Colchón: crédito del Free plan de la cuenta nueva
(`aws-cost-guard`). **Crédito agotado = cuenta suspendida = demo caída.**

Regla: si el crédito restante baja del **30%**, congelar lo que gasta (SageMaker training, Bedrock)
y usar solo ejemplos cacheados.

## Cuenta

| Dato | Valor |
| --- | --- |
| Fecha de creación | _pendiente (H0)_ |
| Plan | Free (nuevo) |
| Crédito inicial (US$100 + Explore AWS) | _pendiente_ |
| Vencimiento del crédito (confirmar en Billing → Credits) | _pendiente_ |

## Prueba de servicios en H0

Una llamada mínima real por servicio, antes de elegir el reto.

| Servicio | Llamada de prueba | Resultado | Fecha |
| --- | --- | --- | --- |
| SageMaker (G0) | cuota `ml.m5.xlarge` training (**por defecto 0**) + job mínimo CPU, 1 instancia, timeout corto | _pendiente_ | |
| ECR | crear repo + push de imagen mínima (o algoritmo integrado si falla) | _pendiente_ | |
| Bedrock | `converse` con un modelo chico, `max_tokens` bajo | _pendiente_ | |
| S3 / Lambda / API Gateway / CloudFront | recurso mínimo desde SAM (`sam validate --lint`) | _pendiente_ | |

## Seguimiento por hito

| Hito | Fecha y hora | Crédito restante (US$) | % del inicial | Gasto estimado del hito | Nota |
| --- | --- | --- | --- | --- | --- |
| H0 | | | | | |
| H1 | | | | | |
| H2 | | | | | |
| H3 | | | | | |
| H4 (deploy) | | | | | |
| H5 | | | | | |

## Estimación antes del deploy (SIN VERIFICAR contra precios vigentes)

Órdenes de magnitud para la demo (tráfico de jurado, no producción). Los precios exactos no se consultaron: confirmar en la
calculadora de AWS y en Billing antes de aprobar. Lo único que puede acercarse a dólares es SageMaker y Bedrock; el resto es céntimos o Free tier.

| Servicio | Uso previsto | Control de costo | Orden de magnitud |
| --- | --- | --- | --- |
| Lambda arm64 256 MB | cientos de invocaciones | concurrencia reservada 5, timeout 10 s | ~US$0 (Free tier) |
| API Gateway HTTP API | cientos de requests | throttling 5 rps / burst 10 | ~US$0 |
| S3 (2 buckets) | < 10 MB | privados, sin lifecycle largo | ~US$0 |
| CloudFront | tráfico de demo | OAC, sin WAF | ~US$0 (Free tier) |
| CloudWatch Logs | poco volumen | retención 3 días | ~US$0 |
| SageMaker training | 1 job, 1× `ml.m5.xlarge`, `MaxRuntimeInSeconds` 900 | sin endpoint; verificar que el job termine | centavos a pocos dólares |
| Bedrock | modelo chico, `max_tokens` ≤ 300, 3 casos | timeout 3 s, fallback a plantilla; opcional | centavos |

Total esperado: **muy por debajo del tope de US$10**; el riesgo real es dejar algo encendido (endpoint/notebook de SageMaker) o que
Bedrock no esté disponible en la región. Tras el deploy: `scripts/teardown.ps1` después del anuncio de ganadores (17-dic).

## Decisión si un servicio se bloquea

Se decide en el momento (A pagar con tope ~US$10, o B plan B sin ese servicio). Registrar acá
la decisión, quién la tomó y la fecha.
