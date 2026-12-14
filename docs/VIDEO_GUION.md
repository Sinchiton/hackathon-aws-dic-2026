# Guion del video (objetivo 4:30; límite 5:00)

Grabar **sobre la URL pública**, apenas termine el deploy. Tener a mano una captura de cada caso por si Bedrock o la red fallan.
Decir siempre: "solo investigación; no es diagnóstico".

| Tiempo | Qué se ve | Qué se dice |
| --- | --- | --- |
| 0:00–0:25 | Título + pantalla inicial | Problema: un score de un modelo sin evidencia no se puede auditar. VitalGraph convierte la salida del modelo en evidencia localizable, con incertidumbre y abstención. Reto 1: Copilotos. |
| 0:25–1:00 | Diagrama de arquitectura (README) | Rust de punta a punta: lectura de ECG, features de ritmo, modelo logístico entrenado en SageMaker, API en Lambda, copiloto con Bedrock, web en S3 + CloudFront. |
| 1:00–2:00 | **Subir** el par de ejemplo A07042 (`web/public/samples/`) | Datos públicos de PhysioNet Challenge 2017 (ODC-By). La carga solo acepta registros del catálogo. Procesa y marca "patrón compatible con FA": ~25 picos R sobre el trazado real a 300 Hz. Clic en una evidencia: se marca la ventana exacta de muestras. Mover la lente 2 s / 4 s / 8 s: no hay llamadas a la nube. |
| 2:00–2:40 | Inspector: factores y literatura | Cada factor con su valor, unidad y barra a favor/en contra; fuentes contextuales. El puntaje 0,84 **no está calibrado y no es una probabilidad**. |
| 2:40–3:20 | **Copiloto** (solo si Bedrock quedó verificado): "¿Qué no puede concluir el sistema?" | Responde solo con los hechos firmados del análisis; los ids de evidencia se validan y llevan a la lente. Si Bedrock no está habilitado, **saltear este tramo y no mostrarlo**. |
| 3:20–3:50 | Subir A03081 (caso irregular) | El sistema **se abstiene**: había 3 picos, todos en una ráfaga de ruido. Sin clase, sin puntaje, sin porcentaje: pide readquirir. Esto es una característica, no un fallo. |
| 3:50–4:15 | Ficha del modelo + `docs/audit/METRICS.md` | AUC 0,886, sensibilidad 0,534, especificidad 0,911 (línea base sin la compuerta nueva). Honestidad: detecta ~1 de cada 2 FA; split por registro sin ID de paciente; el test oficial es privado. |
| 4:15–4:30 | Consola AWS / repo | Servicios usados, costo mínimo y teardown. Repo público, sin secretos. Cierre. |

## Qué NO decir
- No "diagnostica", "detecta enfermedad" ni "listo para uso clínico". No comparar con el ranking del Challenge.
- No afirmar nada de Bedrock/SageMaker que no se haya ejecutado de verdad antes de grabar.
- No mostrar porcentajes: no hay calibración.
