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

- `exam-ecg`: `minimum_r_peaks` default 2 (muy bajo); validar el detector contra anotaciones reales.
- `exam-lab`: el parser de rangos rechaza límites negativos; `Support` en rango ficticio es ambiguo.
- `web/src/App.tsx` tiene líneas larguísimas (legibilidad); partir en componentes cuando haya tiempo.
- La API devuelve `signal` solo para casos reservados sintéticos/públicos con licencia; nunca para entrada de usuario.
- `evidence`: unificar `Contribution`/`Prediction` de `core` y `model`; agregar versión del método.

## Hecho (últimas rondas)

<ronda · tarea · commit de merge>
