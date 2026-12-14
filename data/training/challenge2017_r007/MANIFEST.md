# Insumos de entrenamiento r007 (PhysioNet/CinC Challenge 2017)

Tablas **derivadas** por registro (features de variabilidad RR y decisión de calidad). No contienen la señal cruda ni datos de personas.
Atribución: PhysioNet/Computing in Cardiology Challenge 2017 v1.0.0, DOI `10.13026/d3hm-sf11`, Open Data Commons Attribution License (ODC-By) v1.0.

| Archivo | Filas de datos | SHA-256 |
| --- | ---: | --- |
| `features.csv` | 7294 (registros analizados) | `c546661f254a0427b93def73ff8fdd8dad1e8e2c1b0f17ba9890596ed41a85f1` |
| `classes.csv` | 8528 (registros leídos) | `1f8993eaa46e16b1256c402d3ac3dc6217896a2eabfb8879fa07c8d203237733` |

Se versionan **byte a byte** (`-text` en `.gitattributes`): el hash no depende de `autocrlf`. Verificar con `sha256sum`.

## Procedencia

Generados con la versión de `vitalgraph-ingest extract` previa a la compuerta de integridad (8.528 leídos, 7.294 analizados, 1.234 abstenciones por calidad). El `extract` actual aplica la compuerta y da **6.580** filas, así que ya no regenera estos archivos: por eso se versionan.
Son los insumos exactos del modelo `artifacts/model.json`. Split por grupo con semilla 42 (60/20/20): train 5.116, validation 1.705, test 1.707.

## Reproducir el modelo (verificado)

```text
vitalgraph-train train --input features.csv --classes classes.csv --output <dir> \
  --data-provenance challenge2017_public --target atrial_fibrillation
```

Verificado el 14-dic-2026 en Windows: el `model.json` resultante es idéntico campo por campo a `artifacts/model.json` (incluido `checksum_sha256` `86a376ee…`) y el `metrics.json` es idéntico byte a byte al de la corrida r007.
`classes.csv` debe estar **en el mismo directorio** que `features.csv`: el entrenador lo busca ahí (canal `train` de SageMaker).
