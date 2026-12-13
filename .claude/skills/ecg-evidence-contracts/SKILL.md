---
name: ecg-evidence-contracts
description: Contratos v1 de VitalGraph (Exam, Observation, Locator, Prediction, EvidenceItem, Source, Recommendation), reglas de abstención, contribuciones del modelo y uso permitido de Bedrock. Usar al diseñar o revisar core, exam-ecg, evidence, la API o la UI de evidencia.
---

# Contratos de evidencia (specs/MVP.md es la fuente)

## Tipos

- `Exam` = id, kind, provenance, schema_version, payload_ref, modality metadata.
- `Observation` = id, code, value, unit, reference_range?, quality, locator.
- `Locator` (unión etiquetada): signal(channel,start_sample,end_sample,sampling_hz) ·
  table(row,field) · image(frame,x,y,w,h) · text(start,end) · time_window(start,end).
  Solo `signal` y `table` se implementan; el resto queda tipado, sin implementación.
- `Prediction` = model_id, model_version, target, score, score_kind, quality,
  abstain_reason?, features, contributions.
- `EvidenceItem` = observation_id?, locator?, claim, direction (support/against/uncertain),
  contribution?, method, source_ids, limitations (+ ID, versión del método).
- `Source` = id, title, URL/DOI, year, section, review_status, license/reuse_status.
- `Recommendation` = action (REVIEW | ROUTINE_REVIEW | REACQUIRE_FOR_REVIEW | INDETERMINATE),
  evidence_ids, caveats. **Sin tratamiento ni prioridad clínica automática.**

## Reglas

1. Core agnóstico de AWS y del tipo de examen; adapters con validate/normalize/features/locate.
2. Contribución = `w_i * x_i_estandarizado` en escala logit, intercepto aparte; no es
   causalidad. Hay test de reconstrucción numérica del logit.
3. Picos e intervalos trazables a índices de muestra originales. **No afirmar ausencia de
   onda P** si no se midió: va como limitación.
4. **Abstenerse** ante ruido, variables faltantes, fuera de dominio o error.
5. "No detectado" ≠ sano. El score no calibrado se muestra como score, no como probabilidad.
6. No fabricar citas ni mapas de calor. Fuentes con DOI/sección/permiso de reutilización;
   no ingerir guías completas (solo links, metadatos y resúmenes propios).
7. **Bedrock** solo redacta a partir de hechos y fuentes permitidas, con modelo chico y
   `max_tokens` acotado; se validan los IDs de la salida; **plantilla** si falla o la
   cuota es 0. Cachear por caso.
8. Casos reservados mínimos: positivo objetivo, negativo y ruido/indeterminado; casos
   sintéticos etiquetados como tales y solo para probar la UI.
9. Adapter de laboratorio sintético: prueba de contrato (observación, unidad, rango ficticio,
   evidencia enlazada), sin predicción médica adicional.
10. Fuera de alcance: diagnóstico, triaje, tratamiento, historias reales, uploads, PACS/DICOM,
    servidor FHIR, múltiples modelos de producción, GPU, certificación clínica.
