---
name: sagemaker-rust-training
description: Entrenar el modelo de VitalGraph en SageMaker (contenedor Rust en ECR o algoritmo integrado), producir un artefacto JSON verificable y registrar G0/G2 con evidencia real. Usar al probar la cuota, lanzar un training job o definir el formato del artefacto.
---

# Entrenamiento en SageMaker (G0 y G2)

Requisito del reto: el modelo **se entrena de verdad en SageMaker**. Entrenar en local y
decir que fue SageMaker incumple el reto: prohibido. Sin endpoint permanente.

## G0 — antes de escribir el modelo (H0)

1. `aws sts get-caller-identity`, `aws configure list`, región efectiva (Ohio para el
   registro de Ecuador), AWS Settings (plan Free, sin upgrade).
2. Cuota `ml.m5.xlarge` for training job usage: **por defecto 0**. Solicitar/verificar.
3. Permisos: S3, ECR, IAM (rol de ejecución mínimo), `sagemaker:CreateTrainingJob`.
4. Smoke job pequeño, 1 instancia, `MaxRuntimeInSeconds` corto. Guardar **ARN, duración,
   costo y digest** en `docs/audit/COSTS.md`.

## Rutas, en orden de preferencia

| Ruta | Cuándo |
| --- | --- |
| A. Contenedor Rust propio (`crates/train`) en ECR | si hay forma de construir y pushear la imagen (WSL+Docker/podman, o CodeBuild/CloudShell). Lee `/opt/ml/input/data/train/`, escribe `/opt/ml/model/` |
| B. XGBoost integrado de SageMaker, invocado con el SDK | si falla ECR/Docker; sin backend Python propio; artefacto adaptado a nuestro contrato |
| C. Notebook de SageMaker | solo si está habilitado y los organizadores lo aceptan |

Si todo falla: documentar el bloqueo y decidir con el humano (`aws-cost-guard` opción A/B).
**Nunca fingir** cumplimiento con entrenamiento local.

## Artefacto (JSON versionado)

`schema_version`, `model_id`, `feature_order`, normalización (media/desvío **solo de train**),
coeficientes, intercepto, clases, versión del extractor, checksum SHA-256. La inferencia
Lambda lo carga desde S3 y verifica el checksum.

## G2 — qué se exige

- Split por paciente si hay ID; si no, por registro, declarando el riesgo residual.
  Normalizar solo con train; validación para umbrales; test intacto; sin etiquetas de test.
- Sensibilidad, especificidad, F1 por clase, matriz de confusión, abstención/cobertura;
  calibración solo si se validó. Test numérico de reconstrucción del logit.
- Licencia y atribución del dataset en `data/` (manifest); no versionar datos brutos.
- Al terminar: desactivar/borrar jobs, notebooks y endpoints de prueba.
