# VitalGraph AI — Rust-first Clinical Evidence Copilot

Proyecto para la **Hackathon AWS desde Cero** de [Código Facilito](https://codigofacilito.com/aws/hackathon)
y AWS (11 al 14 de diciembre de 2026). **Reto 1: Copilotos inteligentes.**

> **Estado (14-dic-2026):** demo desplegada en AWS sobre datos públicos de PhysioNet/CinC Challenge 2017.
> En producción se verificaron el visor ECG, la carga de pares `.hea+.mat` del catálogo, la abstención por latidos
> insuficientes y el copiloto con Amazon Nova Lite bajo demanda. La API verifica la procedencia del modelo r007
> entrenado en SageMaker. Uso de investigación y demostración, sin validación clínica.
> [Registro de despliegues](docs/audit/DEPLOYS.md) · [Promoción de r007](docs/audit/SAGEMAKER_PROMOTION.md).

## Resultados reales (no clínicos)

Modelo de regresión logística sobre 5 features de variabilidad RR, entrenado con 8.528 registros públicos
(7.294 analizables). En el split de test por registro: **AUC 0,886, sensibilidad 0,534, especificidad 0,911,
precisión 0,383, cobertura 82,1 %** (el resto se abstiene; la abstención usa solo el control de calidad, sin etiquetas).
Estas cifras son la línea base **anterior** a la compuerta de integridad (`insufficient_beats`), que abstiene más (cobertura 75,25 % en validación) y no se recalcularon con test.
Es un buscador de patrones para revisión humana: detecta ~1 de cada 2 FA y ~3 de cada 8 alertas son FA. Sin ID de paciente en el dataset (posible fuga) y el test oficial del Challenge es
privado, así que **no es comparable con su ranking**. Detalle y límites: [`docs/audit/METRICS.md`](docs/audit/METRICS.md).
Datos: ODC-By 1.0, DOI `10.13026/d3hm-sf11` ([`docs/audit/DATASETS.md`](docs/audit/DATASETS.md)); los brutos no se versionan.

## El producto

Transforma la salida de un modelo predictivo entrenado en **Amazon SageMaker** en una
orientación comprensible, vinculada a mediciones, con evidencia a favor y en contra,
incertidumbre y fuentes científicas. Solo investigación y demostración con datos públicos
autorizados o sintéticos; **no es diagnóstico, triaje ni tratamiento**.

**MVP:** un adaptador ECG (una derivación) que clasifica patrones compatibles con fibrilación
auricular, ritmo regular, otros ritmos y ruido, **o se abstiene**. Muestra el trazado real de
casos reservados, intervalos RR medidos, contribuciones del modelo, referencias y el
siguiente paso de revisión humana. Un adaptador de laboratorio sintético prueba la
extensibilidad del contrato (no es un segundo modelo clínico).

Una clasificación de ritmo actual **no** es una predicción de inicio futuro; si las bases lo
exigen, AFPDB sustituye el objetivo (no se suma otro modelo).

- **Qué hace hoy:** elegir uno de 10 casos o subir un par `.hea+.mat` del catálogo público
  ([`web/public/samples/`](web/public/samples/README.md)), ver evidencia localizable en el trazado y, si
  Bedrock está habilitado, preguntarle al copiloto (el servidor firma los hechos; el cliente no aporta cifras).
- **Frontend (CP05):** lenguaje médico en español sin códigos internos en la vista principal, resultado
  compacto con abstención explicada por su motivo real, leyenda de tramos basada en las reglas reales del
  visor, inspector fijo al desplazar y copiloto con hilo que sobrevive al cambio de tramo (límite de 300
  caracteres: se bloquea el envío, nunca se trunca). Evidencia y limitaciones en
  [`docs/audit/UI_CP05_REPORT.md`](docs/audit/UI_CP05_REPORT.md).
- **Demo en línea** [VitalGraph AI](https://d3kkbzf1u0jgp3.cloudfront.net/)
- **Video demo (≤ 5 min):** [Ver en Google Drive](https://drive.google.com/file/d/1rihzbIHIOniXKKanYwgGEgZLIgIeUxD9/view?usp=sharing)

## Stack

- Rust estable, Cargo workspace: `serde`, `thiserror`, `tracing`, `tokio`, `lambda_http`,
  AWS SDK for Rust (S3, SageMaker, Bedrock Runtime), regresión logística (`linfa-logistic`
  o `smartcore`, tras prueba de serialización).
- React + TypeScript + Vite (pnpm); trazado ECG en Canvas/SVG.
- AWS: SageMaker + ECR (entrenamiento CPU, un job corto, sin endpoint permanente), S3,
  Lambda (arm64) + API Gateway, CloudFront, Bedrock (modelo chico, `max_tokens` acotado,
  plantilla de respaldo), CloudWatch con retención corta.

## Cómo usamos AWS

| Servicio | Rol en la solución |
| --- | --- |
| SageMaker + ECR | entrenamiento del modelo (artefacto JSON versionado) |
| S3 / CloudFront | datos de casos, artefacto y web estática |
| Lambda + API Gateway | inferencia y evidencia (Rust) |
| Bedrock | Nova Lite responde las preguntas del copiloto con contexto firmado y referencias permitidas. La explicación inicial del ECG se genera con una plantilla. |

Rutas de la API: `GET /api/health`, `GET /api/cases/{id}`, `POST /api/analyze`, `POST /api/chat` ([contrato](docs/design/API_FASE2.md)).
[Diagrama de arquitectura](docs/architecture/ARCHITECTURE.md).

## Cómo trabajamos

**Claude orquesta, Codex implementa, el humano dirige.**

```text
Claude (orquestador)
  ├─ reparte tareas en hasta 3 slots
  ├─ cada slot = 1 minion Codex = 1 rama = 1 worktree (GitFlow)
  └─ cuando un slot termina: revisa el diff -> gates (tests, seguridad, costo)
     -> commit -> merge --no-ff a develop -> cierra worktree/rama -> siguiente tarea
```

- Ramas: `main` (hitos, siempre desplegable) · `develop` · `feature/*` · `bugfix/*`.
- Hitos H0–H5 y gates G0–G4: `.claude/skills/hackathon-hitos`.
- Commits convencionales.

## Desarrollo local

1. Copiar `.env.example` a `.env` y completarlo. **`.env` nunca se commitea.**
2. Credenciales de AWS por perfil (`~/.aws`), nunca en el repo.
3. Probar contra el [AWS Emulator](https://docs.aws.amazon.com/emulator/latest/userguide/what-is-service.html)
   (`https://127.0.0.1:9297`) cuando cubra el servicio; el resto se prueba real con datos de prueba.
4. El deploy a AWS real se hace una sola vez, al final (`.claude/skills/aws-deploy`).
5. Verificar: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
   `cargo test --workspace --locked`; web: `cd web && pnpm install --frozen-lockfile && pnpm typecheck && pnpm test`.
6. Reproducir el modelo (datos en `CHALLENGE2017_DIR`, fuera del repo):
   `vitalgraph-ingest extract --dir $CHALLENGE2017_DIR --out artifacts/run` y
   `vitalgraph-train train --input artifacts/run/features.csv --classes artifacts/run/classes.csv --output artifacts/run/model --data-provenance challenge2017_public --target atrial_fibrillation`.
7. API local: `cargo lambda watch -P 9000 -p vitalgraph-api` (con `VITALGRAPH_CASES_DIR=data/cases` y
   `VITALGRAPH_MODEL_PATH=artifacts/model.json`); la web usa `/api` (proxy de Vite hacia `127.0.0.1:9000`); en AWS la API vive en el mismo origen vía CloudFront `/api/*`.

Instalación de herramientas: [`docs/context/SETUP_HERRAMIENTAS.md`](docs/context/SETUP_HERRAMIENTAS.md).

## Seguridad y costo

- Línea base de amenazas con su control: `.claude/skills/security-baseline`.
- Costo mínimo: serverless, sin recursos encendidos 24/7, budgets y límites contra
  "denial of wallet": `.claude/skills/aws-cost-guard`.
- Solo datos públicos o de prueba. Sin PII: la carga solo acepta pares cuyo SHA-256 está en el catálogo público; no se guarda ni se registra su contenido.
- Un resultado "no detectado" no equivale a salud normal. Sin validación clínica.

### Datos y privacidad (revisión previa a hacer público el repo, 14-dic-2026)

- **Secretos:** barrido de todo el historial y de todas las ramas con `gitleaks` 8.30.1 (141 commits, sin
  hallazgos) más búsquedas propias de claves AWS, claves privadas y tokens: nada. Nunca se versionó un
  `.env`; `.env.example` solo trae nombres de variables y dos valores no sensibles. La clave de firma del
  contexto del copiloto no está en el repo: la plantilla SAM la resuelve desde AWS Secrets Manager.
  Es una comprobación por patrones, no una auditoría completa.
- **Datos:** solo registros públicos de PhysioNet (Challenge 2017, ODC-By 1.0) y sintéticos. No hay datos de
  pacientes propios. Se retiró `docs/demo/JS00001.*` (PhysioNet `ecg-arrhythmia`, CC BY 4.0) porque su
  encabezado trae edad y sexo y nada lo usaba; sigue en el historial anterior, que no se reescribió.
- **Identificadores de infraestructura:** el ID de la cuenta AWS aparece en `scripts/deploy.ps1` (ARN del
  entrenamiento r007) y lo devuelve `/api/health`. No es una credencial. Se ocultó en la documentación.
- **Metadatos de Git:** los nombres y correos de autoría de los commits son visibles públicamente.
- **Límites:** las capturas de `docs/audit/` no se revisaron una por una; lo que no está en `origin` no se
  pudo escanear.

## Estructura

```text
crates/       core · exam-ecg · exam-lab · model · evidence · train · ingest · aws-adapter · api
web/          React + TS
infra/        IaC (SAM) y scripts reproducibles
data/         manifests (sin datos brutos ni credenciales)
specs/        alcance y aceptación (MVP.md)
docs/         RESOURCES.md, context/, audit/ (decisiones, costos, gaps)
.claude/ .codex/ scripts/   kit de orquestación
```

Más: [catálogo de recursos](docs/RESOURCES.md) · [alcance](specs/MVP.md) ·
[instrucciones de agentes](AGENTS.md) · [plan](docs/context/PLAN_VITALGRAPH.md).
