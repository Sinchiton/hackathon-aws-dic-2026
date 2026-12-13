# Auditoría de datasets

Estado al 2026-12-13: catálogo preliminar. No se descargaron datasets ni se calcularon checksums.
Los valores no verificados están marcados como `PENDIENTE`; no deben sustituirse por inferencias.

## PhysioNet/CinC Challenge 2017 — P0

- URL oficial: https://physionet.org/content/challenge-2017/1.0.0/
- Versión: `1.0.0`.
- DOI: `PENDIENTE`.
- Licencia: `ODC-By 1.0` según `docs/RESOURCES.md`; confirmar el texto vigente en la página oficial antes de uso o redistribución.
- Atribución: PhysioNet/CinC Challenge 2017, autores y organizadores: `PENDIENTE`.
- Archivos permitidos: `PENDIENTE`; verificar los términos oficiales antes de copiar señales, anotaciones o documentación.
- Checksum: `PENDIENTE` porque no se descargó ningún archivo.
- Estado: no descargado.

Split previsto, sin leakage: usar registro como unidad porque no se ha verificado un ID de paciente. Deduplicar identificadores antes de separar train/validation/test. Si los metadatos revelan un paciente compartido, cambiar la unidad a paciente. Ajustar normalización y umbrales únicamente con train; usar validation para selección; mantener test intacto y sin sus etiquetas durante el entrenamiento. Riesgo residual: `PENDIENTE` confirmar si hay varios registros por persona.

## PAF Prediction Challenge Database (AFPDB, Challenge 2001) — alternativa

- URL oficial: https://physionet.org/content/afpdb/1.0.0/
- Versión: `1.0.0`.
- DOI: `PENDIENTE`.
- Licencia exacta: `PENDIENTE`; debe verificarse en la página oficial antes de uso o redistribución.
- Atribución: PhysioNet, PAF Prediction Challenge Database, autores: `PENDIENTE`.
- Archivos permitidos: `PENDIENTE`; verificar registros, anotaciones y documentación permitidos.
- Checksum: `PENDIENTE` porque no se descargó ningún archivo.
- Estado: no descargado.

Split previsto, sin leakage: usar sujeto como unidad. Los dos registros de cada par deben permanecer en el mismo fold y ningún sujeto puede aparecer en más de train, validation o test. Excluir continuaciones o features que revelen el futuro o la etiqueta. Ajustar normalización y umbrales únicamente con train; usar validation para selección; mantener test intacto y sin sus etiquetas durante el entrenamiento. La cifra de 48 sujetos y la disponibilidad de etiquetas de test requieren confirmación al consultar los metadatos oficiales: `PENDIENTE`.

## Alcance y bloqueos

Este manifest cubre únicamente los dos datasets indicados por `docs/RESOURCES.md` para H0/H1. No se descargó nada por la regla de ronda. DOI, checksums, archivos permitidos, autores completos y varios detalles de metadatos permanecen `PENDIENTE`; por tanto, no se autoriza todavía ingestión ni redistribución.
