# CHALLENGE — Hackathon AWS desde Cero (Código Facilito + AWS)

Fuente: reglamento (última actualización 09-dic-2026), FAQ y canal de retos del Discord,
pegados por el usuario. **Reto: SIN ELEGIR.**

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

- Reto elegido: _sin elegir_
- Problema concreto / pregunta que respondemos:
- Equipo: **2 personas** (las dos se registran en la entrega final)
- Créditos de la hackathon: las bases no mencionan créditos de AWS → preguntar a `@mentor`
- Cuenta AWS: **Free plan (tentativo)**. Riesgo: puede bloquear Bedrock, Transcribe,
  Textract o Athena. Validar en H0 con una llamada real antes de elegir el reto
  (`aws-cost-guard`)
- Stack **ACEPTADO**: backend **Python 3.13** en una Lambda con rutas (arm64) + API Gateway
  HTTP API · frontend **TypeScript + React + Vite** (SPA estática, pnpm) en Amplify Hosting ·
  IaC **AWS SAM**
- Laptop y límites: `docs/context/ENTORNO_LAPTOP.md` (máximo 3 minions)

### Plan B si el Free plan bloquea un servicio

| Reto | Plan B |
| --- | --- |
| 1 Copilotos | **ninguno**: el reto exige Bedrock + SageMaker. Si alguno está bloqueado, no es viable con Free plan |
| 2 Datos | consultas predefinidas en Lambda (sin Athena); Bedrock solo para redactar el hallazgo |
| 3 Impacto social | Polly + Translate sin Bedrock (flujo guiado con pasos fijos) |
