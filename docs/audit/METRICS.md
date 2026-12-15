# Métricas del modelo (datos reales públicos, no clínico)

Generadas el 2026-12-13 con `vitalgraph-ingest extract` + `vitalgraph-train train` sobre PhysioNet/CinC Challenge 2017
(8.528 registros, ODC-By 1.0, ver `DATASETS.md`). Los artefactos viven fuera del repo (`F:\artifacts\challenge2017-r007`);
`artifacts/model.json` es el modelo desplegable. Reproducir: ver README.

## Pipeline

- Extracción: 8.528 leídos, **7.294 analizados**, 1.234 abstenciones del gate de calidad o de entrada.
- Modelo: regresión logística con 5 features de variabilidad RR, pesos por clase balanceados con frecuencias de train.
  Umbral elegido **solo en validación** (maximiza F1 de FA): 0,753. Split por registro estratificado: 5.116 / 1.705 / 1.707.
- **La abstención usa solo el gate de calidad de `exam-ecg`** (`quality_gate`). La versión anterior de estas métricas abstenía además
  por la etiqueta real `~`, que en inferencia no existe: era optimista. La vista con etiqueta queda aparte (`label_assisted` en `metrics.json`).

- El artefacto desplegable se regeneró con `--target atrial_fibrillation` (antes la etiqueta era el literal `target`). Se reentrenó con los mismos
  datos y semilla: pesos, medias, desvíos, intercepto, umbral y `metrics.json` son idénticos (0 diferencias); solo cambian `target` y el checksum.

## Resultados en test (sin ayuda de etiquetas)

| Métrica | Valor |
| --- | --- |
| Cobertura (cubiertos / total) | 82,1 % (1.401 de 1.707) |
| AUC (cubiertos) | 0,886 |
| Sensibilidad FA | 0,534 (70 de 131 FA cubiertas) |
| Especificidad | 0,911 |
| Precisión | 0,383 (70 verdaderos de 183 alertas) |
| F1 FA | 0,446 |

El modelo anterior (entrenado y con umbral 0,59 elegidos con ayuda de la etiqueta `~`) mostraba sensibilidad 0,82 y especificidad 0,83: esas
cifras eran optimistas y se retiraron. **El umbral es una decisión de producto, no una verdad**: `threshold_curve` en `metrics.json`
da el compromiso (p. ej. umbral 0,60 → sensibilidad 0,80 / especificidad 0,82 en test). Para un buscador que prioriza no perder FA
convendría uno más bajo; no se eligió mirando test.

## Gate de calidad medido sin etiquetas

| Clase real | Registros (test) | Abstenidos por el gate |
| --- | --- | --- |
| N | 990 | 17,9 % |
| A | 148 | 11,5 % |
| O | 513 | 16,4 % |
| ~ (ruido) | 56 | **50,0 %** |

- El gate atrapa la mitad de los registros ruidosos del test; en la extracción completa atrapó 102 de 284 (36 %).
- De los `~` que pasan el gate, **13 se marcan como posible FA**: el ruido es una fuente real de falsas alarmas.
- El gate también abstiene ~18 % de registros limpios N/A/O (cobertura perdida sin necesidad).

## Límites (leer antes de citar cualquier cifra)

- La precisión es baja por la prevalencia (~8,7 % FA) y porque la clase `O` (otros ritmos) se confunde con FA.
- Sin ID de paciente: una persona puede estar en train y test (posible fuga). El test oficial del Challenge es privado: estos
  números **no son comparables** con su ranking.
- Features y umbrales de ingeniería, sin validación clínica. Nada aquí es diagnóstico.

En CP05 se conservó la línea base r007. Los 1.401 registros evaluables de test contienen 70 verdaderos positivos,
61 falsos negativos, 113 falsos positivos y 1.157 verdaderos negativos (FA contra el resto). Los conteos derivan
de los totales publicados y excluyen las 306 abstenciones. No se recalculó el test con la compuerta posterior.
A03081 se usa para comprobar abstención y pertenece al split de entrenamiento reproducido.
