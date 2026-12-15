# Promoción del modelo r007 de Amazon SageMaker

- Job completado: `arn:aws:sagemaker:us-east-2:<ID_DE_CUENTA>:training-job/vitalgraph-fa-r007-20261214-183643`.
- Entrenamiento en Ohio con una instancia `ml.m5.xlarge`, 38 s de entrenamiento y 38 s facturables.
- PhysioNet/CinC Challenge 2017 r007, DOI `10.13026/d3hm-sf11`, licencia ODC-By 1.0 y semilla 42.
- Split de 5.116 registros de entrenamiento, 1.705 de validación y 1.707 de test. Los siete casos de demostración permanecieron en test.
- Test con 1.401 registros evaluados y 306 abstenciones. AUC 0,885731, sensibilidad 0,534351, especificidad 0,911024 y cobertura 82,0738 %.
- Umbral de decisión 0,7529626046741937. Los pesos, el intercepto y la normalización coinciden con el modelo original.

## Artefactos y procedencia

El SHA-256 de `model.json` es `5a084f95325f2d9c034e971bceb63e132e53db43a020ece8bee47490a8ca4b35`, con checksum interno `86a376ee0474493705d4411f83899e3e9cc59d201ca04898e78a8c9e4f538c55`. El SHA-256 de `metrics.json` es `4e7f26e5bfc732cf5623cba7991042078394af0c5b478a5e3f0f1479ce0926e0`.

El stack usa una clave S3 específica del job. La Lambda verifica el SHA-256 de los bytes antes de anunciar el ARN en `model_provenance` para salud, casos y análisis de catálogo. La ficha del modelo muestra esa procedencia cuando la API la declara.

## Verificación de la promoción original

- [VitalGraph AI](https://d3kkbzf1u0jgp3.cloudfront.net/) conserva la misma URL. El stack `vitalgraph` está en `UPDATE_COMPLETE`.
- Versión del artefacto promovido en S3: `KttmwCu2182mPnVn59LlCVlYDrty94jk`. Versión anterior respaldada: `nTZTaToIcS6uRLb4kktCX.OE0BpUBtVB`.
- Los diez casos ECG y los cinco pares del catálogo respondieron HTTP 200. A07042 señaló un patrón compatible con FA, A03081 se abstuvo y el par alterado devolvió `422 not_in_catalog`.
- Se verificaron los buckets privados, HTTPS, las cabeceras de seguridad y los límites de API Gateway de 2/4 para la API y 1/1 para chat. Bedrock sigue desactivado.

La publicación posterior habilitó Nova Lite. CP05 comprobó que `/api/health` conserva el ARN y SHA-256 de r007.
[Despliegue vigente](DEPLOYS.md) · [Auditoría CP05](CP05_BACKEND_AUDIT.md).

## Rollback

El objeto anterior conserva la clave `model/model.json`. Para volver a la versión anterior se restaura el template empaquetado y los parámetros del stack previo y se publica su `index.html` respaldado. Se invalida la caché de CloudFront para el índice y se comprueba la misma URL pública.
