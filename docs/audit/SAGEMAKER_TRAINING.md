# Entrenamiento en SageMaker: procedimiento y criterios de aceptación

Estado (14-dic-2026): **el job de SageMaker todavía no se lanzó.** Este documento fija qué se entrena, con qué insumos y cuándo un resultado se acepta.
La UI y el video dicen "entrenamiento local" hasta que exista un job real con ARN registrado en `COSTS.md`.

## Qué se entrena y por qué con estos insumos

Se entrena con los CSV de `data/training/challenge2017_r007/` (ver `MANIFEST.md`), no con la extracción actual (6.580 filas, con la compuerta de integridad aplicada).
El split por grupo es un *shuffle con semilla* de la lista de grupos (`crates/train/src/split.rs`): depende del orden y la cantidad de filas. Con 6.580 filas, solo 3 de los 7 casos demo quedan en test (A07042 y A07259 caen en train; A07324 y A02955 en validation) y las métricas dejan de ser comparables con la línea base.
Con los CSV de r007 el split es idéntico al original, los 7 demos siguen en test y el modelo es el mismo que ya está en `artifacts/model.json`.

## Verificado localmente antes de gastar nada

Comando (semilla por defecto 42): `vitalgraph-train train --input features.csv --classes classes.csv --output <dir> --data-provenance challenge2017_public --target atrial_fibrillation`.
Resultado en Windows: `model.json` idéntico campo por campo a `artifacts/model.json` (`checksum_sha256` `86a376ee0474493705d4411f83899e3e9cc59d201ca04898e78a8c9e4f538c55`) y `metrics.json` idéntico byte a byte al de r007.

## Contrato del contenedor (`crates/train/src/main.rs`)

Lee el canal `SM_CHANNEL_TRAIN` (o `/opt/ml/input/data/train`), busca el CSV y toma `classes.csv` **del mismo directorio**; escribe en `SM_MODEL_DIR` (`model.json` y `metrics.json`). Debe ir con `--data-provenance challenge2017_public --target atrial_fibrillation`.
Los dos CSV van juntos en el canal `train`. El trainer es determinista (RNG propio con semilla, sin hilos ni `HashMap`).

## Job permitido

Uno solo: 1× `ml.m5.xlarge`, `MaxRuntimeInSeconds` 900, sin endpoint, alarma de presupuesto activa **antes** de lanzarlo. Costo esperado: centavos (`COSTS.md`).

## Criterios de aceptación (comparar contra `artifacts/model.json`)

| Comprobación | Exigencia |
| --- | --- |
| `feature_order`, `classes`, `target`, `schema_version` | iguales |
| `coefficients`, `intercept`, `means`, `std_devs`, `decision_threshold` | iguales, tolerancia ≤ 1e-9 |
| `checksum_sha256` | idealmente `86a376ee…`; si difiere solo por el último dígito de `exp` entre libm de Linux y Windows, vale la tolerancia numérica de arriba |
| `metrics.json` | split 5.116 / 1.705 / 1.707 y los 7 demos de `DEMO_CASES.md` en test; sensibilidad 0,534, especificidad 0,911, cobertura 0,8207 |

Si todo coincide, se sube **solo** ese `model.json` a S3 (sin recompilar la Lambda) y se actualiza la procedencia de la UI con el ARN real.
Si algo no coincide, **no se promueve** y se investiga antes de tocar la demo.

## Evidencia a registrar tras el job

ARN, estado final, instancia, duración, URI S3 del artefacto, SHA-256, costo, y los `model.json` y `metrics.json` de SageMaker. Pegarlo en `docs/audit/COSTS.md` y `DEPLOYS.md`.

## Qué no se hace

Entrenar con los 6.580 filas sin fijar el split; subir el modelo de prueba local (umbral 0,774); dejar endpoints o notebooks; fingir el entrenamiento con una corrida local.
Reentrenar con la compuerta aplicada a los datos es una mejora posterior: exige un manifiesto de split explícito (`--split-manifest`), que hoy no existe.
