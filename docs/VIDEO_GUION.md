# Guion del video (objetivo 4:30; límite 5:00)

Grabar **sobre la URL pública**, apenas termine el deploy. Tener a mano una captura de cada caso por si Bedrock o la red fallan.
Decir siempre: "solo investigación; no es diagnóstico".

| Tiempo | Qué se ve | Qué se dice |
| --- | --- | --- |
| 0:00–0:25 | Título + pantalla inicial | Problema: un score de un modelo sin evidencia no se puede auditar. VitalGraph convierte la salida del modelo en evidencia localizable, con incertidumbre y abstención. Reto 1: Copilotos. |
| 0:25–1:00 | Diagrama de arquitectura (README) | Rust de punta a punta: lectura de ECG, features de ritmo, modelo logístico entrenado en SageMaker, API en Lambda, narración con Bedrock con respaldo de plantilla, web en S3 + CloudFront. |
| 1:00–2:00 | Caso `case-irregular` (registro real A03081) | Datos públicos de PhysioNet Challenge 2017 (ODC-By). Trazado real a 300 Hz. Score no calibrado 0,93 → "revisar". Clic en una evidencia: se marca la ventana exacta de muestras. Evidencia a favor, en contra e incierta, con limitaciones. |
| 2:00–2:40 | Caso `case-regular` (A08387) | Score 0,08 → revisión rutinaria. "No detectado no equivale a sano." |
| 2:40–3:20 | Caso `case-noisy` (A00022) | El sistema **se abstiene**: calidad insuficiente, pide readquirir. Esto es una característica, no un fallo. |
| 3:20–4:00 | Ficha del modelo + `docs/audit/METRICS.md` | AUC 0,886, sensibilidad 0,534, especificidad 0,911, precisión 0,383, cobertura 82,1 % (sin ayuda de etiquetas). Honestidad: detecta ~1 de cada 2 FA y ~3 de cada 8 alertas son FA; split por registro sin ID de paciente; el test oficial es privado; el gate de ruido atrapa solo parte de los registros ruidosos. |
| 4:00–4:30 | Consola AWS rápida / repo | Servicios usados (S3, CloudFront, Lambda, API Gateway, SageMaker, Bedrock), costo mínimo y teardown. Repo público, sin secretos. Cierre. |

## Qué NO decir
- No "diagnostica", "detecta enfermedad" ni "listo para uso clínico". No comparar con el ranking del Challenge.
- No afirmar nada de Bedrock/SageMaker que no se haya ejecutado de verdad antes de grabar.
