# ADR-0001 — Backend y entrenamiento en Rust

- Estado: **aceptado** (13-dic-2026, decisión del usuario: "Rust completo")
- Contexto: el plan VitalGraph (`docs/context/PLAN_VITALGRAPH.md`) es Rust-first y prohíbe
  backend Python sin ADR. El stack previo del kit era Python 3.13 + SAM. Laptop con poco
  disco y sin Docker; quedan ~2 días.

## Decisión

Workspace Cargo: inferencia y evidencia en Lambda Rust (`lambda_http`, arm64, SAM +
cargo-lambda); entrenamiento con un binario Rust (`crates/train`) en SageMaker; artefacto
JSON portable (orden de features, normalización, coeficientes, checksum). Frontend
React/TS sin cambios. Se conserva SAM como IaC.

## Alternativas descartadas

| Opción | Por qué no |
| --- | --- |
| Híbrido (train SageMaker built-in, Lambda Python) | contradice el plan; el usuario eligió Rust completo |
| Python completo | pierde el diferencial Rust-first y reescribe AGENTS/README |

## Riesgos y control

| Riesgo | Control |
| --- | --- |
| Imagen de training sin Docker local | H0, timebox 30 min: WSL Debian + Docker/podman, o CodeBuild/CloudShell para construir y pushear a ECR; si no, XGBoost integrado de SageMaker (invocado con el SDK, sin backend Python propio) |
| Cuota `ml.m5.xlarge` training = 0 | G0 en la primera hora; sin cuota -> decisión humana (pedir aumento / pagar con tope), nunca simular |
| Compilación pesada en laptop | un `cargo` a la vez, `CARGO_TARGET_DIR` en F:, `cargo check` antes de `build` |
| Tiempo (~2 días) | recortar P1 (RustAPI, WASM, grafo) antes que H5 |

## Criterio de rollback a Python

Solo si al cerrar el timebox de H0 no hay ruta viable de toolchain Rust + build de Lambda
arm64 en esta laptop. Requiere un ADR nuevo y aprobación del usuario.
