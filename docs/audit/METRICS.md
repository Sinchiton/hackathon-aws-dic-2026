# Métricas del modelo (datos reales públicos, no clínico)

Generadas el 2026-12-13 con `vitalgraph-ingest extract` + `vitalgraph-train train` sobre PhysioNet/CinC Challenge 2017
(8.528 registros, ODC-By 1.0, ver `DATASETS.md`). Los artefactos viven fuera del repo (`F:\artifacts\challenge2017`).

## Pipeline y números

- Extracción: 8.528 leídos, **7.294 analizados**, 1.234 abstenciones por la compuerta de calidad/entrada del propio análisis
  (A 88/738, N 709/5050, O 335/2456, ~ 102/284).
- Modelo: regresión logística (5 features de variabilidad RR), pesos por clase balanceados con frecuencias de train, umbral 0,59
  elegido solo en validación. Split por registro (5.116 / 1.705 / 1.707), estratificado.
- **Test** (cubiertos, 1.373 de 1.707 = 80,4 % de cobertura): sensibilidad FA 0,817 · especificidad 0,829 · precisión 0,335 ·
  F1 0,476 · AUC 0,893. Con abstenciones contadas como "no FA": sensibilidad 0,723 · especificidad 0,864 · AUC 0,886.
- Train y valid dan AUC 0,87: no hay sobreajuste visible, pero tampoco hay ganancia más allá de 5 features de ritmo.

## Lectura honesta

- La **precisión es baja (~1 de cada 3 alertas de FA es FA)** por la prevalencia (~8,7 %) y por clase `O` (otros ritmos),
  que el modelo confunde con FA (115 de 513 marcados). Es un buscador de patrones para revisión humana, no un clasificador fiable.
- **Cuidado con la clase `~`:** en `train`, `should_abstain` abstiene siempre que la etiqueta real sea `~`. En inferencia no se
  conoce esa etiqueta; la abstención real por ruido es la del gate de calidad de `exam-ecg`, que solo atrapó **102 de 284** (36 %).
  La cobertura 0 % en `~` es por construcción, **no** una propiedad medida del sistema. Deuda: medir el gate de calidad sin etiquetas.
- Sin ID de paciente: una persona puede estar en train y test (fuga posible). El test oficial del Challenge es privado: estos
  números **no son comparables** con el ranking del Challenge.
- Features y umbrales son de ingeniería, sin validación clínica. Nada aquí es diagnóstico.
