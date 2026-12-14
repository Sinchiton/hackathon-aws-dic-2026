# Especificación MVP v0.1

## P0
- Un modelo ECG entrenado en SageMaker, binario Rust propio en contenedor ECR si habilitado; baseline de regresión logística. Clasificación de ritmo presente; confirmar aceptación del reto. Si se exige futuro, AFPDB es opción de alcance alternativo, no un segundo modelo obligatorio.
- Tres casos reservados como mínimo (positivo objetivo, negativo y ruido/indeterminado); incluir otros ritmos si entrenados. Trazado real, frecuencia de muestreo y localizadores medidos; casos sintéticos etiquetados solo para probar UI.
- Mostrar score no calibrado como tal; no convertirlo en probabilidad clínica. Razones matemáticas a favor/en contra, limitaciones y fuente; acción de revisión humana. Abstención obligatoria.
- Workspace web público en AWS, sin upload de usuarios, API solo IDs permitidos, repo público y README, video <5 min.
- Test de contrato con adaptador de laboratorio sintético: renderizar observación, unidad, rango ficticio y evidencia enlazada. No predicción médica adicional.

## UI Studio (G3)
La interfaz sigue `docs/design/UI_STUDIO.md` (workspace: resultado + visor ECG + inspector + fuentes; estados de resultado y abstención; solo datos reales).

## Contratos v1
`Exam` = id, kind, provenance, schema_version, payload_ref, modality metadata.
`Observation` = id, code, value, unit, reference_range?, quality, locator.
`Locator` tagged union: signal(channel,start_sample,end_sample,sampling_hz), table(row,field), image(frame,x,y,w,h), text(start,end), time_window(start,end).
`Prediction` = model_id, model_version, target, score, score_kind, quality, abstain_reason?, features, contributions.
`EvidenceItem` = observation_id?, locator?, claim, direction, contribution?, method, source_ids, limitations.
`Source` = id, title, URL/DOI, year, section, review_status, license/reuse_status.
`Recommendation` = action enum REVIEW/ROUTINE_REVIEW/REACQUIRE_FOR_REVIEW/INDETERMINATE, evidence_ids, caveats. No treatment.

## Pruebas y aceptación
- No fuga de datos: split por paciente cuando identificador disponible, sino por registro y pares documentados; declarar riesgo residual. Normalización solo en train; validación para umbrales, test intacto. No entrenar con etiquetas de test.
- Regresión logística: contribuciones exactas `w_i * standardized_feature_i` en escala logit, intercepto separado; no causalidad. Validar reconstrucción numérica; picos e intervalos trazables a índices originales. No inventar ausencia de ondas P si no se midió.
- Reportar sensibilidad, especificidad, F1 por clase, matriz de confusión, abstención/cobertura; calibración solo si validada. Test de entradas ruidosas, faltantes, unidades y límites.
- Evidencia favorable y desfavorable basada en contribuciones o mediciones; alternativas no medidas etiquetadas como limitaciones. IDs y enlaces válidos; plantilla si Bedrock falla.
- Medir p50/p95 cold/warm, memoria, tamaño binario, GB-s, tokens y costo de entrenamiento. Comparar variantes con misma carga; no prometer ahorro.
- Despliegue Free con límites y roles mínimos; probar URL en ventana privada, desactivar recursos de entrenamiento al concluir. No publicar datos sensibles.

## P1 opcional
Bedrock para reformular explicación, grafo navegable de evidencia, comparación de casos, benchmark RustAPI/TOON, WASM. Solo tras P0.

## Fuera de alcance
Diagnóstico real, triaje urgente, tratamientos, historias clínicas reales, uploads libres, PACS/DICOM completo, servidor FHIR, radiología/EEG clínico, agentes autónomos, múltiples modelos de producción, entrenamiento GPU, suscripciones de pago y certificación clínica.

## Hitos (horas efectivas orientativas)
H0 0–1: verificar SageMaker/ECR, smoke job autorizado, cerrar specs. Si no hay ruta de entrenamiento, documentar bloqueo y reconsiderar categoría.
H1 1–4: fixtures y dataset, normalización, split, features, API contract; frontend en paralelo con fixtures.
H2 4–7: entrenamiento SageMaker y evaluación, artefacto, inferencia, evidencia. Integración local.
H3 7–10: visualización real, revisión, referencias, abstención, prueba adaptador tabular.
H4 10–12: desplegar HTTPS, seguridad, pruebas, métricas, README. Congelar alcance.
H5 12–14: demo y video 4:40, verificación de entregables. Mantener margen y descanso. Ajustar a horas restantes reales.

## UI Focus (G3, CP UX-02)

Recorrido inicio → intake → validación → análisis → resultado → nuevo análisis y Focus Viewer (vista general + ventana + detalle). Detalle en `docs/design/UI_FOCUS.md`; criterios `UX-01..20` en `specs/UX_ACCEPTANCE.md`. Sin carga real de archivos ni historial en esta entrega.
