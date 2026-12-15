# Casos demo seleccionados — H3

La selección se ejecutó con vitalgraph-ingest select-demo, semilla fija 42,
particionado por grupos 60/20/20 y solo registros del split TEST como reserva
interna. No se calcularon métricas del modelo con test: se evaluó cada candidato
solo para comprobar los criterios de selección y escribir los fixtures.

El artefacto usado fue F:\artifacts\challenge2017-r007\model\model.json,
modelo real vitalgraph-logistic-local v0.1.0, con umbral de ingeniería
0,7529626047. El score es no calibrado y no clínico. Los picos y evidencias se
localizan en índices de la señal original; los casos sin abstención tienen
detección sana según el gate de ingeniería.

| Fixture | Registro | Clase | Duración (s) | Picos | Score | Resultado |
| --- | --- | --- | ---: | ---: | ---: | --- |
| case-af-clean-1 | A07042 | A | 17,5333 | 25 | 0,8409207938 | FA marcada; buena calidad |
| case-af-clean-2 | A07028 | A | 16,46 | 30 | 0,8457110215 | FA marcada; buena calidad |
| case-normal-1 | A02231 | N | 30 | 48 | 0,2921054890 | no marcada; revisión rutinaria |
| case-normal-2 | A07259 | N | 20,5333 | 23 | 0,1339395495 | no marcada; revisión rutinaria |
| case-other-1 | A02446 | O | 30 | 40 | 0,3858084286 | no marcada; revisión rutinaria |
| case-af-false-negative | A07324 | A | 30 | 36 | 0,6360501292 | FA no marcada; detección sana |
| case-noisy-demo | A02955 | ~ | 30 | 4 | — | abstención insufficient_beats |

Los dos casos FA limpios cumplen n_peaks >= 20, pasan el gate y superan el
umbral del artefacto. El falso negativo es FA, pasa el gate y queda por debajo
del umbral sin inventar una abstención. El caso ruidoso no expone score.
Todos los archivos están en data/cases/, con el formato de
case-irregular.json: id, source_record, reference_class, sampling_hz,
gain_per_mv, attribution y signal_mv.

En CP05 el caso A07042 y su par de carga conservaron `REVIEW`, con 24 intervalos R-R y un token firmado.
A03081 es un caso adicional de auditoría, no un registro del test: tres detecciones en la ráfaga final,
abstención `insufficient_beats` y predicción nula. [Resultados del sondeo](CP05_BACKEND_AUDIT.md).

## Procedimiento reproducible

vitalgraph-ingest select-demo
  --dir F:\datasets\challenge2017\training2017
  --out data\cases
  --split-source F:\artifacts\challenge2017-r007
  --model F:\artifacts\challenge2017-r007\model\model.json
  --seed 42

La atribución incluida en cada fixture es: PhysioNet/Computing in Cardiology
Challenge 2017 v1.0.0, DOI 10.13026/d3hm-sf11, Open Data Commons Attribution
License (ODC-By) v1.0. Son registros públicos autorizados para la demo y no
datos de usuario ni evidencia clínica.
