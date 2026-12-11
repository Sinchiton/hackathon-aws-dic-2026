# Seguimiento de costos y crédito

Presupuesto: **objetivo US$0**; máximo absoluto ~US$10 entre los dos, último recurso.
Sin créditos de la hackathon. Colchón: crédito del Free plan de la cuenta nueva
(`aws-cost-guard`). **Crédito agotado = cuenta suspendida = demo caída.**

Regla: si el crédito restante baja del **30%**, congelar lo que gasta (SageMaker, Bedrock)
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
| Bedrock | `converse` con un modelo chico | _pendiente_ | |
| SageMaker | job mínimo de prueba | _pendiente_ | |
| Polly | `synthesize-speech` | _pendiente_ | |
| Translate | `translate-text` | _pendiente_ | |
| Athena | consulta mínima | _pendiente_ | |
| Transcribe / Textract | job mínimo (si el reto los usa) | _pendiente_ | |

## Seguimiento por hito

| Hito | Fecha y hora | Crédito restante (US$) | % del inicial | Gasto estimado del hito | Nota |
| --- | --- | --- | --- | --- | --- |
| H0 | | | | | |
| H1 | | | | | |
| H2 | | | | | |
| H3 | | | | | |
| H4 (deploy) | | | | | |
| H5 | | | | | |

## Decisión si un servicio se bloquea

Se decide en el momento (A pagar con tope ~US$10, o B plan B sin ese servicio). Registrar acá
la decisión, quién la tomó y la fecha.
