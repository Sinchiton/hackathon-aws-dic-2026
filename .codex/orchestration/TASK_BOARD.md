# Task Board — HackathonAws

Cola priorizada para el modo FIFO. Base del snapshot: commit `<sha>` de `develop`.
Antes de convertir una fila en brief, contrastarla con `git log` (un snapshot viejo miente).

## En vuelo

| Slot | Rama | Worktree | Tarea | Archivos que posee |
| --- | --- | --- | --- | --- |
| r001-web | feature/r001-web | ..\worktrees-hackathonaws\r001-web | listo, sin lanzar | `web/**` |
| r001-data | feature/r001-data | ..\worktrees-hackathonaws\r001-data | listo, sin lanzar | `data/**`, `docs/audit/DATASETS.md` |
| r001-core | (sin worktree) | — | brief listo; espera scaffold Rust + rustup | `crates/core/**` |

## Cola

| # | Tarea | Depende de | Paquete/archivos | Reasoning |
| --- | --- | --- | --- | --- |
| 1 | H0: scaffold del workspace Rust (`rust-toolchain.toml`, `Cargo.toml`, crates vacíos que compilan, `.env.example`) | OK del usuario para instalar rustup | raíz, `crates/*/Cargo.toml` | medium |
| 2 | G0 (humano + orquestador, no minion): `sts get-caller-identity`, cuota SageMaker, ECR, smoke job, Bedrock converse | cuenta AWS | `docs/audit/COSTS.md` | — |
| 3 | `crates/core`: contratos v1 + reglas de abstención + tests | 1 | `crates/core/**` | high |
| 4 | `web/` con fixtures (selector de casos, visor ECG, panel de evidencia) | 1 | `web/**` | medium |
| 5 | Dataset: registrar URL/versión/licencia/checksum, split sin leakage (manifest) | G0 | `data/**`, `docs/audit/` | medium |
| 6 | `crates/exam-ecg`: lectura, calidad, picos R/RR, locators | 3, 5 | `crates/exam-ecg/**` | high |
| 7 | `crates/model` + `train`: regresión logística, artefacto JSON, contribuciones | 3, 6, G0 | `crates/model/**`, `crates/train/**` | high |
| 8 | SageMaker training real + evaluación (G2) | 7 | `infra/`, `docs/audit/` | — (orquestador) |
| 9 | `crates/evidence` + `api` + `aws-adapter`; Bedrock con fallback | 3, 7 | `crates/evidence/**`, `crates/api/**`, `crates/aws-adapter/**` | high |
| 10 | Integración web+API, seguridad, deploy único (H4) | 4, 9 | `web/**`, `infra/**` | — (orquestador) |

## Deuda generada

- `train/metrics.rs`: `ratio()` devuelve 0.0 con denominador 0, así que un test sin positivos reporta
  sensibilidad 0.0 en vez de "no definida" (engañoso). Pasar a `Option<f64>`/null y avisar en `metrics.json`.
- `train/metrics.rs` + `model::predict`: `select_threshold` llama `predict` O(n²) y cada `predict`
  re-verifica el checksum (SHA-256 + serde). Con Challenge 2017 (~1.700 en valid) será lento: exponer
  una predicción ya verificada en `model` o cachear el scores.
- `train`: split sin estratificar por clase (un test puede quedar sin positivos).
- `exam-ecg`: `minimum_r_peaks` default 2 (muy bajo); validar el detector contra anotaciones reales.
- `exam-lab`: el parser de rangos rechaza límites negativos; `Support` en rango ficticio es ambiguo.
- INTEGRACIÓN: el umbral elegido en `train` (metrics.json) no viaja en `ModelArtifact`; `evidence` usa
  `review_score_threshold=0.5` fijo. Agregar `decision_threshold` al artefacto y usarlo.
- INTEGRACIÓN web<->api: `web` exige `signal` (array de números) y usa IDs fijos `synthetic-positive|negative|noise`
  (ALLOWED_CASE_IDS en `web/src/api/client.ts`); la API debe devolver la señal de casos públicos/sintéticos y esos IDs,
  o se ajusta el cliente. Verificar al mergear `r004-api`. `App.tsx` tiene líneas muy largas: legibilidad.
- `evidence`: unificar `Contribution`/`Prediction` de `core` y `model`; agregar versión del método.

## Hecho (últimas rondas)

<ronda · tarea · commit de merge>
