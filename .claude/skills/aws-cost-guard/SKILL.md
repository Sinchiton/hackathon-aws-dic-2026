---
name: aws-cost-guard
description: Mantener el costo de AWS al mínimo y evitar facturas sorpresa (budgets, free plan, recursos sin always-on, denial of wallet, teardown). Usar antes de crear cualquier recurso AWS, al elegir servicio o modelo, al revisar IaC y al terminar la hackathon.
---

# AWS Cost Guard

El costo es un **requisito**, no un deseo. Un recurso olvidado puede costar más que todos
los premios.

## Presupuesto (decisión del usuario)

- Los organizadores **confirmaron que no hay créditos de AWS** para la hackathon.
- **Objetivo: US$0 de plata propia.** Máximo absoluto: **~US$10 entre los dos**, solo como
  último recurso ("estirando todo") y con decisión explícita.
- El colchón real es el **crédito del Free plan de una cuenta nueva**, no la hackathon.

## Datos oficiales del Free plan (FAQ, Términos y /free de AWS)

- **Solo clientes nuevos.** Quien ya tuvo cuenta no tiene Free plan ni créditos. Un crédito
  por cuenta, no transferible.
- US$100 al registrarse + hasta US$100 más con las actividades de **"Explore AWS"** (dentro
  de los 6 meses). Total: hasta US$200.
- Dura **6 meses o hasta agotar el crédito**, lo que pase primero. No se extiende.
- Al terminar: la cuenta se suspende/cierra y a los 90 días se borra todo, salvo upgrade.
- No exige tarjeta a la mayoría de clientes nuevos. Sin cargos hasta pasar a plan pago o
  activar servicios exclusivos del plan pago (por ejemplo, **Bedrock AgentCore: no usarlo**).
- Unirse a una **AWS Organization** pasa la cuenta a pago y pierde los créditos: no hacerlo.
- Bedrock figura "disponible en ambos planes", pero hay reportes de cuentas nuevas con
  cuota en 0. **No verificado:** SageMaker, Athena, Textract, Transcribe, Polly, Translate.
- El vencimiento de los créditos tiene conflicto entre fuentes (6 vs 12 meses): confirmar
  en Billing → Credits.

## Antes de crear el primer recurso (H0)

1. **Una sola cuenta nueva**, creada una vez, con el Free plan. Los dos usan **usuarios IAM
   propios con MFA**; no se comparte el root. **Prohibido crear varias cuentas para juntar
   créditos** (los Términos lo impiden).
2. **Explore AWS:** completar las actividades en H0; cuestan centavos y suman hasta
   US$100 de crédito.
3. **Gate de H0:** una llamada mínima real a **cada servicio que use el reto** (por ejemplo,
   `bedrock-runtime converse` con un modelo chico, `polly synthesize-speech`,
   `translate translate-text`, un job de SageMaker de prueba) **antes de elegir el reto**.
   Se anota el resultado en `docs/audit/COSTS.md`.
4. **Si un servicio queda bloqueado: no se hace upgrade sin decisión explícita.** Opciones,
   que elige el usuario en ese momento:
   - **A. Plan pago con tope.** Mantiene el reto, pero se cobra desde ahí. Tope duro
     ~US$10. El límite de gasto por proyecto de AWS arranca en US$20, así que **no sirve**
     para este tope: solo Budgets + disciplina. El upgrade **no tiene vuelta atrás**; los
     créditos restantes se conservan.
   - **B. Plan B sin ese servicio.** Costo US$0, baja el puntaje de "uso de AWS"
     (ver `docs/context/CHALLENGE.md`).
5. MFA en root. Nunca access keys de root.
6. Una sola región (`us-east-1`, salvo que el servicio no esté) y tag
   `project=hackathonaws` en todo, para poder filtrar el costo y hacer teardown.

## Vigilar el crédito (riesgo principal)

**Crédito agotado = cuenta suspendida = demo caída.** Por eso:

- Al cerrar **cada hito**, mirar Billing → Credits y anotar en `docs/audit/COSTS.md`.
- Si queda **menos del 30%**: congelar lo que gasta (SageMaker, Bedrock) y usar solo
  ejemplos cacheados.
- **Budgets son alertas, no frenos.** AWS actualiza la facturación con horas de retraso
  (verificar), así que un Budget no corta un gasto a tiempo. La protección real es
  arquitectónica: sin recursos 24/7, throttling, `max_tokens` (ver abajo).
- Si ya se pasó a plan pago: Budgets con alertas en US$1, US$5 y US$10, Cost Anomaly
  Detection activado y, opcionalmente, una budget action.

## Al elegir servicios

| Preferir | Evitar | Por qué |
| --- | --- | --- |
| Lambda Rust arm64, S3, CloudFront, API Gateway HTTP API | EC2, RDS/Aurora provisionados, NAT Gateway | lo serverless cobra por uso; lo provisionado cobra por hora aunque nadie lo use |
| SageMaker training job corto + **batch transform o Serverless Inference** | endpoint de SageMaker en tiempo real 24/7 | el endpoint cobra por hora encendido |
| Bedrock con modelos chicos (familia Nova Micro/Lite) y `max_tokens` acotado | modelos grandes sin límite | Nova Micro ronda US$0.035 / US$0.14 por 1M tokens de entrada/salida (dato de terceros: **verificar en la página de precios de Bedrock**) |
| Athena sobre datos chicos en S3 (Parquet/particionado) | escanear datasets enormes | Athena cobra por datos escaneados |

Estimar antes de crear: AWS Pricing (MCP o calculadora). Anotar la estimación en
`docs/audit/COSTS.md`.

## VitalGraph: controles específicos

- **SageMaker training:** CPU, **una instancia**, `MaxRuntimeInSeconds` corto, sin GPU, sin
  endpoint permanente ni notebook encendido. La cuota por defecto de `ml.m5.xlarge` en
  training es **0**: pedirla/verificarla en H0 (G0). Anotar ARN, duración y costo del job.
- **ECR:** lifecycle policy (conservar 1-2 imágenes); borrar imágenes de prueba.
- **Bedrock** (P1 de ejecución temprana, pero real): modelo chico, `max_tokens` bajo, contexto
  corto, sin streaming largo; plantilla de respaldo si falla o la cuota es 0. Cachear la
  recomendación por caso (los casos son un set cerrado de IDs).
- **Lambda Rust:** `arm64`, memoria mínima que cumpla p95; medir GB-s antes de prometer ahorro.
- **CloudWatch:** retención 3 días, sin trazados ni prompts en logs.
- **Apagado al concluir:** desactivar jobs/notebooks/endpoints de entrenamiento antes de H5.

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
