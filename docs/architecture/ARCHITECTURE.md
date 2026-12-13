# Arquitectura VitalGraph AI

Estado al 2026-12-13: todo lo marcado `[local]` existe en `develop` y está probado en local con **datos reales públicos**
(Challenge 2017) o dobles; lo marcado `[pendiente AWS]` no se ejecutó nunca contra AWS real.

```mermaid
flowchart LR
  U[Navegador] -->|HTTPS| CF[CloudFront + headers de seguridad]
  CF -->|OAC| W[(S3 web privado)]
  CF -->|/api/* mismo origen| AG[API Gateway HTTP API<br/>throttling]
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
| core, exam-ecg, exam-lab, model, evidence, train, ingest | `[local]` con datos reales (ver `docs/audit/METRICS.md`) |
| api (rutas `/health`, `/cases/{id}`), web, casos reales con atribución | `[local]` probados por HTTP real; E2E de navegador en r007 |
| aws-adapter: `S3ObjectStore`, `BedrockNarrator`, `ArtifactLoader` | `[local]` compilan y pasan con dobles; `[pendiente AWS]` ejecución real |
| plantilla SAM (`infra/template.yaml`) | `sam validate --lint` OK; **no desplegada** |
| Lambda arm64 | compila con `cargo lambda build --arm64` (≈11 MB); no ejecutada en AWS |
| SageMaker real, Bedrock real, deploy | `[pendiente AWS]` (requiere credenciales; ver `DEPLOY_CHECKLIST.md`) |

Reglas del diseño: sin upload (solo IDs permitidos), sin endpoint de SageMaker permanente,
sin trazados ni prompts en logs, `TemplateNarrator` si Bedrock falla o no está habilitado.
