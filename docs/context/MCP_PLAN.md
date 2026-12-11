# MCP Plan — HackathonAws

Estado: **investigación, nada instalado**. Bases ya leídas (`CHALLENGE.md`). El reto no
está elegido, así que la selección es provisoria.

Fuentes leídas: README y catálogo de `github.com/awslabs/mcp`
(`awslabs.github.io/mcp/servers`, 63 tarjetas) y página de instalación. Sin leer
verbatim: la sección "Getting Started with Claude Code" del README (no aparece Codex en lo
leído). Verificar ahí antes de configurar.

## Dato clave

El README de `awslabs/mcp` dice que **Agent Toolkit for AWS es el sucesor** y que algunos
proyectos se mueven allá. Entonces, para lo general, arrancar por:

- `aws configure agent-toolkit` (requiere AWS CLI >= 2.35): detecta agentes, instala skills,
  configura el **AWS MCP Server** (remoto, alojado por AWS, GA según anuncio de AWS).
  Búsqueda de docs y descubrimiento de skills sin credenciales; la API sí pide cuenta e IAM.
- Skill `aws-emulator` (README del emulador): `aws agent-toolkit add-skill --skill-name aws-emulator`.

## Núcleo (sirve para cualquier vertical, seguro con el emulador)

| MCP | Por qué | Instalación |
| --- | --- | --- |
| AWS Documentation MCP | docs actuales de AWS; es nuestra "fuente de verdad" | `uvx awslabs.aws-documentation-mcp-server@latest` |
| AWS Knowledge MCP (remoto) | docs, ejemplos de código, contenido oficial | `https://knowledge-mcp.global.api.aws` (http) |
| AWS Pricing MCP | estimar costos antes de diseñar | `uvx awslabs.aws-pricing-mcp-server@latest` (nombre por confirmar) |

## Por reto (bases oficiales: solo hay 3 retos)

| Reto | MCPs | Además |
| --- | --- | --- |
| 1 Copilotos | **SageMaker AI** (con `--allow-write` apagado por default) · **Bedrock AgentCore** (docs) · Bedrock KB Retrieval si hay RAG | Pricing |
| 2 Datos | **Data Processing** (Glue/EMR/Athena) · **S3 Tables** · RODA (datasets abiertos) | Pricing |
| 3 Impacto social | **Translate** · Location (si hay trámites con mapa) · RODA | Pricing |

Común a los tres: Documentation + Knowledge + **Pricing** (estimar costo antes de crear:
`aws-cost-guard`).

## Por vertical (candidatos de la investigación inicial)

| Vertical | MCPs que ayudan |
| --- | --- |
| Copilotos inteligentes | **Bedrock AgentCore** (agentes, memoria, gateways) · **Bedrock Knowledge Bases Retrieval** (RAG con citas) · Document Loader · Strands Agents (externo, solo en README) |
| Inteligencia de Datos | **S3 Tables** · **Redshift** · **Data Processing** (Glue/EMR/Athena) · DynamoDB · **RODA** (datasets abiertos) |
| Impacto social | RODA (datos abiertos) · **Translate** (75+ idiomas) · Location Service · Bedrock KB |
| Videojuegos | cobertura MCP floja: DynamoDB · Serverless/Lambda · Step Functions |
| Productividad laboral | Step Functions · SNS/SQS · Lambda Tool · Bedrock KB · Document Loader |

## Reglas

- **Docs-only = seguro. API/cuenta = riesgo.** Un MCP con credenciales actúa sobre AWS real
  (y puede crear recursos que cobran). Solo con decisión explícita del humano, perfil IAM
  de mínimo privilegio, nunca root, y pasando por `aws-cost-guard`.
- Muchos servidores tienen `--allow-write` / `ALLOW_WRITE` / `ALLOW_SENSITIVE_DATA`: dejarlos
  en su default (apagado).
- **Bedrock AgentCore (el servicio/runtime) es exclusivo del plan pago** de AWS: con Free
  plan no se puede usar. El MCP de AgentCore es solo documentación y no se ve afectado.
- **No usar** los marcados deprecated: Cloud Control API, Kendra Index, Q Business, Q Index,
  IAM MCP.
- El emulador cubre solo parte de los servicios y con fidelidad parcial: antes de adoptar un
  MCP de datos/IA, comprobar que su servicio exista en `aws-emulator-main/.../services/` y no
  esté en `issues/things-that-do-not-work/`.
- Cada MCP elegido se registra acá con comando exacto, versión y credenciales que usa.
- `uvx` descarga en cada arranque con `@latest` (lento): fijar versión una vez elegido.
- Codex y Claude Code se configuran por separado (formatos distintos).

## Kiro

**Decisión abierta.** Las bases oficiales no lo mencionan: no es obligatorio. Se considera
una conexión/opción más. Los MCPs de awslabs funcionan igual en Kiro (`~/.kiro/settings/mcp.json`), así
que lo elegido acá no se pierde si se termina usando Kiro. Si fuera obligatorio, replantear
el rol de Claude/Codex.

## Pendiente

- [x] Leer bases (Kiro no obligatorio; sin restricción sobre IA).
- [ ] Elegir reto -> recortar a 3-5 MCPs.
- [ ] Confirmar nombres de paquete exactos (Pricing y otros) en el catálogo antes de instalar.
- [ ] Comprobar en la máquina: uv, docker, aws cli >= 2.35.0, codex.
