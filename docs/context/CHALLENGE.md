# CHALLENGE — Hackathon AWS desde Cero (Código Facilito + AWS)

Fuente: reglamento (última actualización 09-dic-2026), FAQ y canal de retos del Discord,
pegados por el usuario. **Reto elegido: 1 Copilotos (VitalGraph AI).**

## Bases verificadas

| Tema | Dato |
| --- | --- |
| Inicio | 11-dic-2026 17:00 (UTC-6) |
| Cierre de entrega | **14-dic-2026 23:59 (UTC-6)**. Fuera de plazo = no elegible |
| Ganadores | 17-dic-2026, en vivo en YouTube |
| Equipo | 1 a 4 personas. Se registran solo quienes contribuyeron |
| Originalidad | desarrollado dentro del periodo; no publicado ni presentado antes |
| Lenguaje | cualquiera |
| Datos | públicos o de prueba; **nunca** información personal o confidencial real |
| Propiedad intelectual | 100% del equipo (Código Facilito puede usarla para promoción) |
| Kiro | **no aparece** en reglamento, FAQ ni retos: no es obligatorio. Opción abierta |
| Ayuda | `@mentor` en la sala del equipo; `ayuda@codigofacilito.com` |

## Entregables (excluyentes)

- Aplicación web funcional **publicada en AWS**, accesible desde una URL pública.
- Al menos un servicio de AWS.
- Repo **público** en GitHub + README.
- Video de **máximo 5 minutos** (si se pasa, descalificado): objetivos, componentes
  principales, demo funcional y **cómo se usaron los servicios de AWS**. Un video por
  equipo. Código solo sin información sensible.

## Criterios de evaluación

| Criterio | Peso | Qué miran |
| --- | --- | --- |
| Uso de servicios de AWS | **35%** | arquitectura y herramientas usadas (S3, Bedrock, SageMaker, Lambda, RDS, DynamoDB, Aurora, EC2, Amplify…) |
| Impacto tecnológico | 25% | necesidad real; valor en desarrollo, empresa o educación |
| Innovación | 25% | ventaja técnica: rendimiento, recursos, escalabilidad, mantenimiento. Suman diagramas y casos de uso |
| Software funcional y entregables | 15% | repo + README, demo en línea, video |

## Los 3 retos

### Reto 1 — Copilotos inteligentes

**Pregunta:** ¿Cómo lograr que una predicción deje de ser un número difícil de interpretar y
se convierta en una recomendación clara que cualquiera pueda poner en práctica?

- **Exige:** modelo predictivo con **Amazon SageMaker** + capacidades generativas de
  **Amazon Bedrock**, en un área a elección (negocios, salud, educación, agro, ambiente,
  movilidad, finanzas personales…).
- **Tip oficial:** modelo sencillo; lo importante es que la recomendación sea accionable.
- **Arquitectura barata:** dataset público → SageMaker training job corto (sklearn/XGBoost)
  → batch transform o Serverless Inference (**sin endpoint 24/7**) → Bedrock (modelo chico)
  traduce la predicción a recomendación → Lambda + API Gateway → Amplify.
- **Riesgo: alto.** SageMaker lleva tiempo de setup y un endpoint olvidado cobra por hora.
  A favor: usa dos servicios grandes, lo que pesa en el 35% de uso de AWS.

### Reto 2 — Inteligencia de Datos

**Pregunta:** ¿Cómo lograr que cualquier persona en una empresa obtenga respuestas claras a
partir de sus datos, en el momento en que las necesita?

- **Exige:** reunir datos de una o varias fuentes de un área de negocio, organizarlos y
  entregar hallazgos para decidir.
- **Tip oficial:** una sola pregunta de negocio, resuelta de punta a punta.
- **Arquitectura barata:** dataset público en S3 → Glue/Athena → Bedrock text-to-SQL con
  rol de **solo lectura**, solo `SELECT` y allowlist de tablas → Lambda → Amplify.
- **Riesgo: medio.** Inyección SQL vía LLM (`security-baseline` #4 y #5).

### Reto 3 — Impacto Social

**Pregunta:** ¿Cómo lograr que cualquier persona inicie y concluya lo que necesita en un
sitio web, sin importar sus capacidades o condiciones de acceso?

- **Exige:** guiar paso a paso en una actividad digital (entender instrucciones, completar
  un formulario, traducir…), para personas con discapacidad o con barreras lingüísticas,
  tecnológicas, económicas o de contexto.
- **Arquitectura barata:** Bedrock (simplificar/explicar) + Polly (voz) + Transcribe
  (voz → texto) / Translate / Textract (leer un formulario) → Lambda → Amplify.
- **Riesgo: bajo.** Muchos servicios con poca complejidad, demo vistosa, encaja con las
  skills de accesibilidad (WCAG).

### Recomendación (decide el humano)

- **Reto 3** si el equipo es chico o con poca experiencia en ML.
- **Reto 1** si alguien ya usó SageMaker: más puntaje en AWS y más riesgo.

## Decisión

- Reto elegido: **1 Copilotos inteligentes — VitalGraph AI** (`docs/context/PLAN_VITALGRAPH.md`, `specs/MVP.md`)
- Problema concreto / pregunta que respondemos: una predicción ECG (FA / normal / otros / ruido) deja de ser un score opaco y pasa a ser una orientación auditable: señal real, mediciones localizadas, evidencia a favor y en contra, abstención y siguiente paso de revisión humana. Sin diagnóstico ni tratamiento
- Equipo: **2 personas** (las dos se registran en la entrega final)
- Créditos de la hackathon: **no habrá** (confirmado por los organizadores el 11-dic)
- Presupuesto: **objetivo US$0**; máximo absoluto ~US$10 entre los dos, solo como último
  recurso y con decisión explícita
- Cuenta AWS: **nueva, se crea en H0** con Free plan (US$100 + hasta US$100 más con
  "Explore AWS", 6 meses). Una sola cuenta, un usuario IAM por persona, sin Organizations.
  Riesgo: puede bloquear servicios (Bedrock, SageMaker, Transcribe, Textract, Athena sin
  confirmar). Se prueba cada uno en H0 antes de elegir el reto (`aws-cost-guard`)
- Si un servicio se bloquea: **se decide en el momento** entre A) pasar a plan pago con
  tope ~US$10 o B) plan B sin ese servicio (tabla de abajo)
- Stack **ACEPTADO (revisado 13-dic, ADR-0001)**: backend **Rust** (cargo workspace,
  `lambda_http`, aws-sdk-rust, Lambda arm64 + API Gateway HTTP API, SAM + cargo-lambda) ·
  modelo entrenado en **SageMaker** (regresión logística en Rust; fallback XGBoost integrado) ·
  Bedrock (modelo chico) para redactar la recomendación, con plantilla de respaldo ·
  frontend **TypeScript + React + Vite** (SPA estática, pnpm) en S3 + CloudFront
- Bedrock: figura P1 en `specs/MVP.md`, pero el reto lo exige y el Free plan da crédito:
  se ejecuta justo después del núcleo P0, con `max_tokens` acotado y fallback
- Calendario: hitos en horas efectivas (H0–H5, ver `hackathon-hitos`); límite duro 14-dic 23:59
- Laptop y límites: `docs/context/ENTORNO_LAPTOP.md` (máximo 3 minions)

### Plan B si el Free plan bloquea un servicio

| Reto | Plan B (costo US$0) | Si se elige pagar (opción A) |
| --- | --- | --- |
| 1 Copilotos | **ninguno**: el reto exige Bedrock + SageMaker | un entrenamiento corto + batch transform + Bedrock caben en ~US$10 **solo si** se apaga todo al terminar y no hay endpoint 24/7 |
| 2 Datos | consultas predefinidas en Lambda (sin Athena); Bedrock solo para redactar el hallazgo | Athena sobre datos chicos cuesta centavos |
| 3 Impacto social | Polly + Translate sin Bedrock (flujo guiado con pasos fijos) | Bedrock con modelo chico cuesta centavos con `max_tokens` acotado |

Con objetivo US$0, el **Reto 1 es el más riesgoso** (SageMaker sin confirmar en Free plan)
y sube la prioridad del 3 y el 2.
