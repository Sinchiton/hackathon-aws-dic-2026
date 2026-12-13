# Arquitectura VitalGraph AI

Estado: **diseño**. Lo marcado `[local]` existe en `develop` y está probado con datos
sintéticos; lo marcado `[pendiente AWS]` se configura al final (G0, SageMaker, Bedrock, deploy).

```mermaid
flowchart LR
  U[Navegador] -->|HTTPS| CF[CloudFront + headers de seguridad]
  CF -->|OAC| W[(S3 web privado)]
  U -->|GET /cases/id| AG[API Gateway HTTP API<br/>throttling]
  AG --> L[Lambda Rust arm64<br/>vitalgraph-api]
  L --> E[evidence]
  E --> X[exam-ecg: picos R, RR, calidad]
  E --> M[model: logística + contribuciones]
  E --> C[core: contratos + abstención]
  L -->|lee casos y artefacto| D[(S3 datos privado)]
  L -.->|narración opcional| B[Bedrock modelo chico<br/>plantilla de respaldo]
  T[train: SageMaker Training Job] -->|artefacto JSON + checksum| D
```

| Componente | Estado |
| --- | --- |
| core, exam-ecg, model, web (fixtures) | `[local]` |
| evidence, train, exam-lab | `[local]` en curso (ronda r003) |
| api, aws-adapter, plantilla SAM | borrador; sin validar (`sam` no instalado) |
| SageMaker real, Bedrock real, deploy | `[pendiente AWS]` |

Reglas del diseño: sin upload (solo IDs permitidos), sin endpoint de SageMaker permanente,
sin trazados ni prompts en logs, `TemplateNarrator` si Bedrock falla o no está habilitado.
