# Demo JS00001: registro fuera de dominio (ejemplo de rechazo)

Par `JS00001.hea` + `JS00001.mat` de un ECG de 12 derivaciones. **Los archivos ya no están en el repositorio** (ver «Retirada»); se descargan de PhysioNet con los comandos de abajo. **VitalGraph no lo analiza, y eso es lo que
se quiere mostrar**: el sistema rechaza datos fuera de su dominio en vez de inventar un resultado.
Solo investigación; no es diagnóstico ni evidencia clínica.

## Procedencia y licencia

- Base: PhysioNet `ecg-arrhythmia` v1.0.0, registro `WFDBRecords/01/010/JS00001`.
- Licencia: **Creative Commons Attribution 4.0 (CC BY 4.0)**. Hay que citar la base y a sus autores
  (cita completa en <https://physionet.org/content/ecg-arrhythmia/1.0.0/>). Es distinta de la licencia
  ODC-By de las muestras de `web/public/samples/` (Challenge 2017).
- Datos públicos y des-identificados. El encabezado incluye edad (85) y sexo (masculino).
- Descarga (nota: PhysioNet responde con una redirección, hace falta `-L`; sin él se baja un archivo vacío):

```text
curl -L -O https://physionet.org/files/ecg-arrhythmia/1.0.0/WFDBRecords/01/010/JS00001.hea
curl -L -O https://physionet.org/files/ecg-arrhythmia/1.0.0/WFDBRecords/01/010/JS00001.mat
```

## Retirada del repositorio

Se quitaron `JS00001.hea` y `JS00001.mat` del árbol de trabajo el 14-dic-2026 para no publicar edad ni sexo
de un registro que ningún flujo de VitalGraph necesita (ningún test ni script los referenciaba). Siguen
presentes en el historial de Git anterior a ese commit; no se reescribió el historial. Para reproducir el
ejemplo hay que descargarlos y comprobar los hash de la tabla siguiente.

## Archivos de referencia (byte a byte; `.gitattributes` evita que git cambie los saltos de línea)

| Archivo | Bytes | SHA-256 |
| --- | ---: | --- |
| `JS00001.hea` | 689 | `ba1482ac0a6bd7bfd9252c55c08885806be69ab27be52a393ae00d522a46999a` |
| `JS00001.mat` | 120024 | `02e706595b81b24408a66e24a83681e0b5a5798357cc2a9f49165ec07e98e626` |

Formato: 12 derivaciones (I, II, III, aVR, aVL, aVF, V1 a V6), **500 Hz**, 5000 muestras (10 s), 16 bits.

## Diagnóstico de referencia (etiqueta de la base, no salida de VitalGraph)

El encabezado trae `#Dx: 164889003,59118001,164934002` (códigos SNOMED CT de la base):

| Código | Significado |
| --- | --- |
| 164889003 | Fibrilación auricular |
| 59118001 | Bloqueo de rama derecha |
| 164934002 | Onda T anormal |

## Qué hace VitalGraph con este par

El análisis acepta una sola derivación a exactamente 300 Hz, con un cuerpo de hasta 96 KiB, y en el despliegue
público solo pares cuyo hash esté en el catálogo (`data/catalog/public_records.json`). Este par incumple todo
(12 derivaciones, 500 Hz, ~160 KB en base64) y no está en el catálogo. Resultado medido el 2026-12-14
contra la API local en modo `catalog`:

```text
cuerpo de la solicitud: 160782 bytes (límite 98304)
POST /api/analyze -> HTTP 413  {"error":"payload_too_large"}
```

En la interfaz, el selector de archivos lo frena antes de enviarlo: "Un archivo supera el límite de 96 KB" y el
botón "Analizar examen" queda deshabilitado.

**Lo que el sistema no podría afirmar aunque lo aceptara:** el modelo se entrenó con CinC 2017 (una
derivación a 300 Hz, fibrilación auricular frente a ritmo normal). No distingue bloqueos de rama ni anomalías de
la onda T, así que de las tres etiquetas de referencia solo la fibrilación auricular está en su dominio, y con
una derivación a otra frecuencia sería extrapolación.

## Uso en la demo y trabajo futuro

- Video: mostrar este par como la prueba de que el sistema no analiza datos fuera de dominio. Los ejemplos que
  sí se analizan son los cinco de `web/public/samples/`.
- Para analizarlo habría que leer 12 derivaciones, extraer la derivación I, remuestrear de 500 a 300 Hz, subir el
  límite de cuerpo y sumarlo al catálogo, con una validación clínica que hoy no existe. Queda fuera de alcance.
