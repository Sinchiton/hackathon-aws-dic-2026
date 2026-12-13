# Auditoría de datasets

Estado al 2026-12-13: **Challenge 2017 descargado y verificado en parte** (fuera del repo, en
`CHALLENGE2017_DIR`, p. ej. `F:\datasets\challenge2017`). AFPDB sigue sin descargar. Lo no verificado
se marca `PENDIENTE`; no debe sustituirse por inferencias.

## PhysioNet/CinC Challenge 2017 — P0

- URL oficial: https://physionet.org/content/challenge-2017/1.0.0/ · Versión `1.0.0`.
- DOI: `10.13026/d3hm-sf11` (verificado en la ficha oficial el 2026-12-13).
- Licencia: **Open Data Commons Attribution License v1.0** (verificada en la ficha oficial).
- Atribución: PhysioNet/Computing in Cardiology Challenge 2017 v1.0.0. Autores: `PENDIENTE`.
- Descarga: `physionet-open.s3.amazonaws.com/challenge-2017/1.0.0/training2017.zip`, 99.226.822 bytes
  (coincide con `Content-Length`). SHA-256 **calculado localmente**:
  `25fdbab36bb6724b66a4d2c26ff89f6b9d6ff87e6aed714d24cf5bf071cd1255`. PhysioNet no publica
  `SHA256SUMS` para este proyecto (404), así que **no hay checksum oficial** con el que contrastar.
- Contenido verificado: 8.528 registros de una derivación a 300 Hz, `.mat` (MATLAB V4, `int16`, variable
  `val`, ganancia 1000/mV) + `.hea`, etiquetas en `REFERENCE.csv`.
- Clases reales: N=5.050 · A=738 · O=2.456 · ~=284 (N normal, A fibrilación auricular, O otro ritmo, ~ ruido).
  Desbalance notable: A es 8,7 % del total.
- Datos brutos: **no se versionan** (`.gitignore`); solo se versiona este registro y el manifest.

Split sin leakage: la unidad es el registro, porque los metadatos no traen ID de paciente. Se separan
train/validation/test estratificando por clase; normalización y umbrales solo con train; test intacto.
Riesgo residual declarado: una misma persona puede aparecer en más de un registro, y el test oficial del
Challenge es privado, así que nuestro test **no** es el oficial.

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
