VITALGRAPH AI   /   RESEARCH EDITION 

PLAN DE PRODUCTO Y ARQUITECTURA 

# **VitalGraph AI** 

### **Copiloto médico explicable · Rust-first · AWS Free** 

De una predicción a una orientación verificable: mostrar el dato original, localizar mediciones, explicar factores a favor y en contra y vincular literatura científica. El profesional conserva la decisión. Prototipo de investigación, sin uso clínico real. 

### **01 / Alcance competitivo** 

|**Prioridad**|**Entregable**|
|---|---|
|P0|ECG de una derivación, modelo entrenado en SageMaker, casos reservados, evidencia<br>localizable, abstención y orientación a revisión.|
|P0|Web pública AWS, README, repositorio público y video inferior a cinco minutos.|
|P0|Contrato genérico y fixture de laboratorio sintético para probar extensibilidad, no un<br>segundo diagnóstico.|
|P1|Bedrock con referencias permitidas, grafo navegable, benchmark RustAPI y optimización<br>adicional.|
|Fuera|Diagnóstico, triaje, tratamientos, datos de pacientes reales, carga pública, GPU, PACS, FHIR<br>completo y modelos por especialidad.|



### **Elección del objetivo de ML** 

Clasificación de FA actual como primer caso. Confirmar que la organización admite clasificación como modelo predictivo. Si exige anticipación temporal, AFPDB 2001 permite estudiar señales previas al inicio de FA; sustituir el objetivo, no sumar otro modelo. No prometer predicción futura a partir de etiquetas de ritmo presente. 

### **Criterio de éxito** 

Un usuario selecciona un caso de investigación, recibe una clasificación real, localiza las mediciones, consulta evidencias y fuentes y entiende qué revisar. Sin resultados inventados ni promesas de eficacia clínica. 

Hackathon AWS • Reto 1 • Especificación v0.1 • 13 dic 2026 

1 

VITALGRAPH AI   /   RESEARCH EDITION 

## **02 / Diseño desacoplado** 

Monorepo Cargo, núcleo independiente del cloud y del tipo de examen. Adaptadores estáticos compilados, sin sistema de plugins dinámicos durante la hackathon. 

|**Capa**|**Responsabilidad**|
|---|---|
|core|Exam, Observation, Locator, Prediction, EvidenceItem, Source y<br>Recommendation. Reglas de abstención.|
|exam-ecg / exam-lab|Validación, lectura, normalización, features y localización. Laboratorio<br>únicamente fixture sintético.|
|model / train|Entrenamiento, artefacto portable, inferencia y contribuciones; versionado de<br>features.|
|evidence|Enlace a fuentes, contribuciones, limitaciones y revisión humana; plantilla de<br>salida.|
|aws-adapter / api|Clientes SDK, acceso a S3, Lambda HTTP, Bedrock opcional; roles mínimos.|
|web|React/TS: selección de casos, visualizador por modalidad, panel de evidencias y<br>fuentes.|



### **Localizadores tipados** 

|**Modalidad**|**Locator**|
|---|---|
|Señal ECG/EEG|Canal, inicio/fin en muestras, frecuencia|
|Laboratorio|Fila, parámetro, valor, unidad y rango contextual|
|Imagen|Frame y región rectangular; no implementado|
|Documento|Offset de texto o párrafo; no implementado|
|Serie temporal|Inicio, fin y unidad de tiempo|



### **Contrato de salida** 

Cada evidencia referencia la observación original, el método de medición, su versión, dirección (a favor / en contra / incierta), limitaciones y fuentes. El modelo no crea mediciones ni citas. Inspirado en Observation y DiagnosticReport de FHIR R4, sin declarar interoperabilidad certificada. 

Hackathon AWS • Reto 1 • Especificación v0.1 • 13 dic 2026 

2 

VITALGRAPH AI   /   RESEARCH EDITION 

## **03 / Modelo y evidencia** 

### **Baseline Rust** 

Regresión logística con linfa-logistic o SmartCore, previa prueba de ajuste y exportación de pesos. Clasificación binaria o multiclase según datos y tiempo. Artefacto JSON: orden de variables, normalización, coeficientes, interceptos, clases, versión y checksum. Contribuciones exactas w_i × x_i en escala logit; no son efectos causales. XGBoost integrado en SageMaker es alternativa sin backend Python propio. 

### **Extracción y evaluación** 

Medir RR, variabilidad, frecuencia y calidad de señal; señalar picos e intervalos reales. No afirmar ausencia de ondas P sin medición validada. Comparar extractor con anotaciones públicas y pruebas de tolerancia. Separar train/valid/test por paciente cuando exista ID, de lo contrario por registro y declarar limitación. Normalizar solo con train. No usar segmentos posteriores al objetivo temporal. 

|**Resultado**|**Orientación del prototipo**|
|---|---|
|Patrón objetivo|Marcar caso para revisión profesional. Mostrar contribuciones y mediciones.|
|No detectado|Revisión habitual del caso; no significa ausencia de enfermedad.|
|Ruido / fuera de dominio|Abstención: calidad insuficiente o examen no compatible.|
|Contradicción|Indeterminado; revisar mediciones y contexto faltante.|



### **Literatura y confianza** 

Catálogo de referencias con DOI, sección, fecha, permiso de reutilización y estado de revisión. Bedrock opcional únicamente redacta hechos autorizados; validar IDs y utilizar plantilla si falla. No inventar referencias ni ingerir guías completas sin derechos. Guía ACC/AHA 2023, sección 4.2.2: la confirmación visual por profesional es esencial para el diagnóstico inicial de FA. 

Guía ACC/AHA 2023 (DOI) 

FHIR R4 Observation 

Linfa logistic 

Hackathon AWS • Reto 1 • Especificación v0.1 • 13 dic 2026 

3 

VITALGRAPH AI   /   RESEARCH EDITION 

## **04 / AWS Free y Rust** 

Ruta preferida: preparación local → S3 → ECR + SageMaker Training Job → artefacto en S3 → Lambda Rust (inferencia y evidencia) → API Gateway → web React en S3/CloudFront. Bedrock opcional; sin endpoint permanente. 

|**Servicio**|**Uso / control**|
|---|---|
|SageMaker + ECR|Entrenamiento CPU, una instancia, imagen mínima y timeout. Verificar cuota<br>antes de implementar.|
|S3|Datos, modelo, catálogo y web. Buckets privados; OAC si disponible.|
|Lambda / API Gateway|lambda_http, binario Rust; limitar concurrencia y solicitudes; cachear casos.|
|Bedrock|Una explicación opcional, contexto corto, máximo de tokens; fallback plantilla.|
|CloudWatch|Retención corta, latencia, memoria, GB-s; sin datos médicos en logs.|



### **G0: bloqueo real de infraestructura** 

AWS lista SageMaker y ECR para la nueva experiencia Free, pero la cuota predeterminada de entrenamiento ml.m5.xlarge es cero. Confirmar región efectiva (Ohio para registro de Ecuador), roles, permisos de ECR, S3, CreateTrainingJob y despliegue. Probar un job pequeño autorizado. Si ECR falla, probar algoritmo integrado; si training falla, evaluar notebook SageMaker solo si está habilitado y la organización lo acepta. No sustituir por entrenamiento local fingiendo cumplimiento. 

### **Costo: medir, no asumir** 

Ejemplo teórico: 10.000 invocaciones a 512 MB × 200 ms = 1.000 GB-s. A 128 MB × 80 ms = 100 GB-s (90% menos cómputo facturable, antes de mínimos y franquicias). No es un benchmark Rust/Python; medir ambos perfiles y la misma carga. No confundir créditos con recursos ilimitados. Mantener Free, sin actualización a Paid. 

Servicios compatibles Free 

Cuotas SageMaker Entrenamiento con contenedor propio Lambda Rust / precios Precios Lambda 

Hackathon AWS • Reto 1 • Especificación v0.1 • 13 dic 2026 

4 

VITALGRAPH AI   /   RESEARCH EDITION 

## **05 / Datos y recursos** 

Fuentes identificadas, no descargadas ni validadas. Registrar licencia, DOI, checksum y split antes de incorporar. Diferenciar datos públicos reales y simulados. 

|**Dataset**|**Aplicación**|
|---|---|
|Challenge 2017|8.528 registros ECG cortos; FA/normal/otros/ruido. ODC-BY 1.0. P0.|
|AFPDB 2001|50 pares de aprendizaje, 48 sujetos. Alternativa temporal; cohorte pequeña,<br>separar pares.|
|PTB-XL v1.0.3|ECG 12 derivaciones, CC BY 4.0. Expansión.|
|MIT-BIH|ECG anotado, ODC-BY 1.0. Prueba de extractor.|
|Synthea / UCI Heart Disease|Fixture sintético FHIR / tabla histórica de 303 registros. No validación clínica.|
|MedMNIST / EEG Motor<br>Imagery|Pruebas futuras de adaptadores. No uso clínico ni detección de epilepsia.|



Challenge 2017 AFPDB PTB-XL MIT-BIH Synthea UCI Heart Disease MedMNIST EEG Motor Imagery 

### **Repositorios para agentes** 

**rust-anything:** pruebas de equivalencia opcionales, no runtime. **RustAPI:** explorar fachada, OpenAPI, TOON y resiliencia; no asumir compatibilidad Lambda ni ahorros. **AWS SDK Rust:** dependencia principal, crates por servicio y versiones fijadas. 

rust-anything RustAPI AWS SDK Rust 

Runtime Lambda Rust 

Hackathon AWS • Reto 1 • Especificación v0.1 • 13 dic 2026 

5 

VITALGRAPH AI   /   RESEARCH EDITION 

## **06 / Ejecución y entrega** 

Hitos por horas efectivas, orientativos. Ajustar al tiempo real restante. Entrega: 15 diciembre 00:59 Ecuador según las bases compartidas. Mantener margen, descanso e hidratación. 

|**Hito**|**Trabajo y criterio de cierre**|
|---|---|
|H0 / 0–1 h|Cuenta Free, permisos, smoke job SageMaker y decisión de objetivo. Bloqueo =<br>revisar alternativa.|
|H1 / 1–4 h|Datos, licencia, split, extractor y contratos. Frontend en paralelo con fixtures.|
|H2 / 4–7 h|Modelo entrenado, artefacto verificable y evaluación reservada. Integración de API.|
|H3 / 7–10 h|Señal real, contribuciones, fuentes, abstención y fixture tabular.|
|H4 / 10–12 h|HTTPS público, pruebas, README, métricas y seguridad. Congelar funcionalidades.|
|H5 / 12–14 h|Video 4:40, prueba externa y entrega.|



### **Métricas y criterios de aceptación** 

Sensibilidad, especificidad, F1 por clase, matriz de confusión y abstención. Calibración si validada; de lo contrario mostrar score. Verificar localizadores, reconstrucción del logit, citas y limitaciones. Medir p50/p95 cold/warm, memoria, binario, GB-s y costo. Ningún porcentaje inventado. 

### **Guion de video** 

0:00–0:20 problema; 0:20–1:10 caso y señal; 1:10–2:20 razones y localización; 2:20–3:00 contraevidencia y abstención; 3:00–3:40 fuente y siguiente paso; 3:40–4:20 SageMaker, arquitectura y métricas; 4:20–4:40 impacto y límites. 

### **Normas de agentes** 

Specs primero, cambios pequeños y commits frecuentes. Un agente principal; paralelizar solo tareas independientes. Revisar dependencias, licencias y scripts; no instalar ni desplegar sin autorización. No cambiar plan AWS. El ZIP contiene README.md, AGENTS.md, specs/MVP.md y docs/RESOURCES.md. Estos documentos son planificación, no código funcional ni pruebas ejecutadas. 

Hackathon AWS • Reto 1 • Especificación v0.1 • 13 dic 2026 

6 

