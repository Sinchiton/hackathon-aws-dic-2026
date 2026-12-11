---
name: aws-cost-guard
description: Mantener el costo de AWS al mínimo y evitar facturas sorpresa (budgets, free plan, recursos sin always-on, denial of wallet, teardown). Usar antes de crear cualquier recurso AWS, al elegir servicio o modelo, al revisar IaC y al terminar la hackathon.
---

# AWS Cost Guard

El costo es un **requisito**, no un deseo. Un recurso olvidado puede costar más que todos
los premios.

## Antes de crear el primer recurso (H0)

1. **Cuenta nueva con Free plan, si es elegible.** Según AWS, el Free plan no cobra nada
   hasta que pasás a un plan pago. Da US$100 de crédito al registrarte + hasta US$100 más,
   y dura 6 meses o hasta agotar el crédito (verificar la fecha real en Billing → Credits;
   las FAQ de AWS dicen 6 y 12 meses según la página). Es la mejor protección.
   **Riesgo del Free plan:** AWS dice que restringe algunos servicios. Hay reportes en
   re:Post de cuentas nuevas con Bedrock bloqueado (cuota de tokens en 0), y una lista
   comunitaria (2025, no oficial) marca Transcribe, Textract y Athena como no elegibles.
   **Gate de H0:** probar en la cuenta real una llamada mínima a cada servicio que use el
   reto (por ejemplo, un `invoke` a Bedrock con modelo chico) **antes** de elegir. Si
   falla: pasar a plan pago (con budgets, punto 2) o cambiar de servicio.
2. Si la cuenta es paga:
   - **AWS Budgets** con alertas en US$1, US$5 y US$10 (real y pronosticado).
   - **Budget action** que aplique una política de bloqueo al superar el límite.
   - **Cost Anomaly Detection** activado.
3. MFA en root. Nunca access keys de root. Trabajar con un usuario/rol IAM.
4. Una sola región (`us-east-1`, salvo que el servicio no esté) y tag
   `project=hackathonaws` en todo, para poder filtrar el costo y hacer teardown.

## Al elegir servicios

| Preferir | Evitar | Por qué |
| --- | --- | --- |
| Lambda, S3, DynamoDB on-demand, Amplify Hosting, API Gateway | EC2, RDS/Aurora provisionados, NAT Gateway | lo serverless cobra por uso; lo provisionado cobra por hora aunque nadie lo use |
| SageMaker training job corto + **batch transform o Serverless Inference** | endpoint de SageMaker en tiempo real 24/7 | el endpoint cobra por hora encendido |
| Bedrock con modelos chicos (familia Nova Micro/Lite) y `max_tokens` acotado | modelos grandes sin límite | Nova Micro ronda US$0.035 / US$0.14 por 1M tokens de entrada/salida (dato de terceros: **verificar en la página de precios de Bedrock**) |
| Athena sobre datos chicos en S3 (Parquet/particionado) | escanear datasets enormes | Athena cobra por datos escaneados |

Estimar antes de crear: AWS Pricing (MCP o calculadora). Anotar la estimación en
`docs/audit/COSTS.md`.

## Denial of wallet

Un ataque o un bucle puede convertirse en factura. Siempre:

- Throttling en API Gateway (rate + burst) y, si hay API pública, plan de uso.
- Concurrencia reservada en Lambda (límite bajo, por ejemplo 5-10).
- Límite de longitud de entrada y `max_tokens` en cada llamada a Bedrock.
- Nada de reintentos infinitos ni de bucles que llamen a servicios pagos.

## Durante la hackathon

- Revisar Cost Explorer al cerrar cada hito y anotarlo en `docs/audit/COSTS.md`.
- Borrar al momento endpoints, notebooks y jobs de prueba de SageMaker.

## Después (17-dic o al terminar la evaluación)

Teardown con el script del proyecto (filtrar por el tag `project=hackathonaws`): endpoints,
notebooks, buckets, Lambdas, logs con retención. **La demo tiene que seguir viva hasta el
anuncio de ganadores**: no borrar antes del 17-dic.
