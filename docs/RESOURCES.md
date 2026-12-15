# Catálogo de recursos — revisión 13-12-2026

## Repositorios
| Recurso | Uso | Estado |
|---|---|---|
| [rust-anything](https://github.com/erkamyaman/rust-anything) | Comparar ports con referencias, fixtures y gates; MIT | Consulta; instalación opcional |
| [RustAPI](https://github.com/Tuntii/RustAPI) | OpenAPI, fachada, TOON, límites, resiliencia; MIT/Apache-2.0 | Spike opcional; Lambda no demostrado en README |
| [AWS SDK Rust](https://github.com/awslabs/aws-sdk-rust) | Clientes S3, SageMaker, Bedrock; MSRV del README 1.94.1 al consultar | Principal, fijar versiones |
| [Lambda Rust runtime](https://github.com/aws/aws-lambda-rust-runtime) | lambda_http y adaptación AWS | Principal |
| [Cargo Lambda](https://www.cargo-lambda.info/) | Compilación y empaquetado | Evaluar instalación |
| [Linfa logistic](https://docs.rs/linfa-logistic/latest/linfa_logistic/) | Regresión logística | Principal candidato; validar serialización |
| [SmartCore](https://smartcorelib.org/user_guide/quick_start.html) | Alternativa ML Rust | Spike |

## Datasets públicos candidatos (no descargados)
| Dataset y enlace oficial | Tipo | Aplicación / limitación |
|---|---|---|
| [PhysioNet Challenge 2017](https://physionet.org/content/challenge-2017/1.0.0/) | 8.528 ECG cortos etiquetados, una derivación; ODC-BY 1.0 | P0 clasificación FA/normal/otros/ruido. Test original privado; crear split propio sin afirmar evaluación oficial. |
| [AFPDB 2001](https://physionet.org/content/afpdb/1.0.0/) | 50 pares de aprendizaje, 48 sujetos, ECG antes y lejos del inicio | Alternativa de anticipación temporal; pequeña, pares por sujeto; excluir continuaciones de features. Verificar licencia y disponibilidad de etiquetas test. |
| [PTB-XL v1.0.3](https://physionet.org/content/ptb-xl/1.0.3/) | 12 derivaciones; CC BY 4.0 | Futuro, split por paciente; modalidad más rica. |
| [MIT-BIH](https://physionet.org/content/mitdb/1.0.0/) | Registros largos con anotaciones; ODC-BY 1.0 | Validación independiente de detección de latidos; diferencias de población y adquisición. |
| [UCI Heart Disease](https://archive.ics.uci.edu/dataset/45/heart+disease) | 303 registros, 13 variables, incluye colesterol y glucemia categórica | Futuro tabular; cohorte histórica pequeña, no equivale a laboratorio completo. |
| [Synthea](https://github.com/synthetichealth/synthea) | Generador de historias sintéticas, FHIR | Fixture laboratorio/documento, no prueba de eficacia clínica. |
| [MedMNIST](https://medmnist.com/) | Imágenes reducidas; licencias por subconjunto | Futuro visual; expresamente no destinado a uso clínico. |
| [EEG Motor Movement/Imagery](https://physionet.org/content/eegmmidb/1.0.0/) | EEG multicanal de tareas motoras | Futuro para probar adaptador, no dataset de epilepsia. |

Antes de descarga: registrar URL, versión, DOI, licencia específica, checksum, archivos permitidos y atribución. No mezclar poblaciones ni inferir etiquetas no incluidas. Nunca publicar archivos que incumplan términos. Los datos públicos de investigación no son necesariamente sintéticos.

## Literatura y estándares
- [ACC/AHA/ACCP/HRS AF 2023](https://doi.org/10.1016/j.jacc.2023.08.017), sección 4.2.2: confirmación visual por profesional; referencia externa, no validación de nuestro modelo.
- [PhysioNet Challenge 2001](https://moody-challenge.physionet.org/2001/): anticipación de FA paroxística, metodología histórica y publicaciones.
- [FHIR R4 Observation](https://hl7.org/fhir/R4/observation.html), [DiagnosticReport](https://hl7.org/fhir/R4/diagnosticreport.html): inspiración semántica; no declarar conformidad FHIR completa.
- [ESC AF 2024](https://doi.org/10.1093/eurheartj/ehae176): referencia bibliográfica para revisión; comprobar términos de reutilización antes de incorporar texto a software/IA. No ingerir guías completas por defecto. Solo resúmenes propios autorizados, links y metadatos.

## AWS
- [Servicios nueva experiencia](https://docs.aws.amazon.com/accounts/latest/reference/supported-services-sign-up-new.html), [Free plan](https://docs.aws.amazon.com/accounts/latest/reference/bcm-lite-free-tier.html), [regiones](https://docs.aws.amazon.com/accounts/latest/reference/project-regions.html), [cuotas SageMaker](https://docs.aws.amazon.com/general/latest/gr/sagemaker.html).
- [Contenedor de entrenamiento](https://docs.aws.amazon.com/sagemaker/latest/dg/your-algorithms-training-algo-dockerfile.html), [rutas de artefactos](https://docs.aws.amazon.com/sagemaker/latest/dg/model-train-storage-env-var-summary.html).
- [Lambda Rust](https://docs.aws.amazon.com/lambda/latest/dg/lambda-rust.html), [precios Lambda](https://aws.amazon.com/lambda/pricing/).
- [Guía de Converse](https://docs.aws.amazon.com/bedrock/latest/userguide/conversation-inference.html), [contrato Converse](https://docs.aws.amazon.com/bedrock/latest/APIReference/API_runtime_Converse.html) y [ejemplos Bedrock Runtime en Rust](https://docs.aws.amazon.com/sdk-for-rust/latest/dg/rust_bedrock-runtime_code_examples.html). Referencias de roles, uso y errores para CP05.
- Free plan: créditos sujetos a elegibilidad; ECR y SageMaker listados, no garantizan permisos o cuotas efectivas. Región asignada según país. No usar cross-region ni actualizar plan automáticamente. Revisar AWS Settings antes y después de los jobs.
