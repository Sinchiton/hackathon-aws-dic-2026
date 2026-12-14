# Auditoría del catálogo de uploads

Estado: implementación de M4 en `feature/r014b-upload`.

## Alcance y control

`POST /api/analyze` acepta únicamente el objeto JSON `{ "hea", "mat_b64" }`, con
cuerpo máximo de 96 KiB. En modo `catalog` se calcula

`SHA-256(bytes UTF-8 de hea concatenados con bytes decodificados de mat)`.

El valor debe existir en `data/catalog/public_records.json`, que se embebe con
`include_str!`; la Lambda no necesita leer el filesystem para autorizar un par.
El contenido no se persiste ni se registra. La respuesta de upload no expone el
nombre declarado en `.hea`, `record_id` ni `reference_class`.

El modo predeterminado es `catalog`. `VITALGRAPH_UPLOAD_MODE=off` desactiva la ruta;
un valor distinto de `off`, `catalog` u `open` también la deja en `off`. `open` es
exclusivamente para pruebas locales y nunca debe configurarse en la URL pública.
El catálogo es la barrera de datos; el aviso de uso no se considera un control de
privacidad.

## Fuente y atribución

Los registros provienen del directorio de solo lectura
`F:\datasets\challenge2017\training2017`; no se copiaron datos brutos fuera de los
cinco pares de demostración. La fuente pública es PhysioNet/Computing in Cardiology
Challenge 2017 v1.0.0, DOI `10.13026/d3hm-sf11`, bajo Open Data Commons Attribution
License (ODC-By) v1.0. Cada entrada conserva clase, duración y tamaño del `.mat`.

El catálogo contiene los siete registros de `docs/audit/DEMO_CASES.md`, A03081 para
`case-irregular`, A08387 para `case-regular` y A00022 para `case-noisy`.

## Generación reproducible

El subcomando no copia los archivos fuente y escribe únicamente el manifiesto:

```text
vitalgraph-ingest catalog --dir F:\datasets\challenge2017\training2017 --out data/catalog/public_records.json --records A07042,A07028,A02231,A07259,A02446,A07324,A02955,A03081,A08387,A00022
```

También acepta los IDs como argumentos posicionales. La implementación valida la
cabecera WFDB, el MAT int16 little-endian, un canal, 300 Hz y el rango de duración
de ingeniería de 2.700–20.000 muestras; estos límites no son valores clínicos.

## Samples incluidos

Se incluyeron cinco pares autorizados en `web/public/samples/`:

| Registro | Uso de demo | `.hea` | `.mat` |
| --- | --- | ---: | ---: |
| A07042 | FA limpio | 81 B | 10.544 B |
| A07028 | FA limpio | 84 B | 9.900 B |
| A02231 | normal | 82 B | 18.024 B |
| A02446 | otro ritmo | 83 B | 18.024 B |
| A03081 | irregular; abstención | 84 B | 11.292 B |

`web/public/samples/README.md` repite la atribución y marca las muestras como
**solo investigación**. Las pruebas de upload verifican que cada par pertenece al
catálogo y comparan predicción, abstención y observaciones/picos con su fixture de
`data/cases/`.

## Límites de esta evidencia

Los fixtures y el emulador son evidencia de integración local, no evidencia de
seguridad ni validación clínica. El modelo conserva score no calibrado y la API
mantiene la abstención ante entradas insuficientes o incoherentes.
