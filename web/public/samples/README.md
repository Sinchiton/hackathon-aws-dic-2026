# Muestras públicas para `/api/analyze`

Estos cinco pares `.hea` + `.mat` son copias de registros públicos autorizados del
PhysioNet/Computing in Cardiology Challenge 2017 v1.0.0. La procedencia es el
directorio `training2017` del conjunto de entrenamiento local; el catálogo del
repositorio fija el SHA-256 del par exacto que puede analizar la API.

La reutilización se hace bajo Open Data Commons Attribution License (ODC-By) v1.0.
Atribución y DOI: PhysioNet/Computing in Cardiology Challenge 2017 v1.0.0,
`10.13026/d3hm-sf11`. Los registros corresponden a dos ejemplos de FA, uno normal,
otro ritmo y A03081, que es el caso irregular reservado.

Los archivos se incluyen únicamente para facilitar una demostración reproducible.
**Solo investigación; no son datos de usuario ni evidencia clínica.** El modo
`catalog` acepta únicamente pares cuyo hash está en `data/catalog/public_records.json`.
El modo `open` es solo para pruebas locales y nunca es el valor predeterminado.
Aviso: solo investigación.
