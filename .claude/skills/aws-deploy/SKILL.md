---
name: aws-deploy
description: Flujo de despliegue - probar primero contra el AWS Emulator local, después desplegar en AWS real (Amplify Hosting o S3+CloudFront, Lambda, API Gateway) y hacer smoke test sobre la URL pública. El deploy es uno solo, al final (H4); antes solo sam validate/build. Usar al preparar o ejecutar el deploy.
---

# AWS Deploy

El entregable es una **web app en AWS real con URL pública**. El emulador sirve para
testear antes de desplegar, no reemplaza el deploy.

**Cuándo:** un **único deploy al final, en H4** (decisión del usuario; ver
`hackathon-hitos`). Hasta entonces todo corre en local. Lo que sí se hace antes, en cada
cambio de infraestructura: `sam validate --lint` y `sam build`, para no descubrir errores
de la plantilla recién el 14-dic.

## Flujo

```text
1. local + emulador   -> la lógica que llama a AWS pasa contra https://127.0.0.1:9297
                         (aws-emulator-dev). Si el servicio no está en el emulador o es un
                         gap conocido: se testea directo en AWS real con datos de prueba.
2. gates               -> verify-gates + security-baseline + secrets-env
3. deploy real         -> IaC/CLI a AWS, región única, tag project=hackathonaws
4. smoke test          -> sobre la URL pública: carga, flujo principal, headers de seguridad
5. registrar           -> URL, versión (commit) y fecha en docs/audit/DEPLOYS.md
```

## Arquitectura base (ajustar al reto)

- Front: **Amplify Hosting** (lo más rápido), o S3 privado + CloudFront con OAC.
- API: API Gateway + Lambda (con throttling y concurrencia reservada: `aws-cost-guard`).
- Datos e IA: según el reto (S3, DynamoDB, Athena, Bedrock, SageMaker, Polly…).
- HTTPS en todo y headers de seguridad en CloudFront (`security-baseline` 16-17).

## Comandos (stack aceptado)

```powershell
# backend (src/backend, template.yaml de SAM)
sam validate --lint
sam build
sam deploy --guided        # SOLO la primera vez: guarda samconfig.toml (sin secretos)
sam deploy                 # las siguientes

# frontend (src/frontend)
pnpm install --frozen-lockfile
pnpm build                 # genera dist/ -> Amplify Hosting (o S3 privado + CloudFront)

# teardown (aws-cost-guard, después del 17-dic)
sam delete
```

Optimizaciones fijas: **una sola Lambda con rutas** (menos roles IAM y menos deploys),
arquitectura `arm64`, API Gateway **HTTP API** con throttling por stage, logs con
retención de 3 días, Lambda fuera de VPC (sin NAT Gateway).

## Demo a prueba de fallas

- Tener ejemplos precalculados o cacheados del flujo principal: si una cuota de Bedrock
  falla durante la grabación, la demo sigue.
- Grabar el video **apenas termine el deploy** (inicio de H5), sobre la URL pública: no
  dejarlo para la última hora.

## Cambio de endpoint entre emulador y AWS

Mismo código y distinta configuración: el endpoint sale de `.env`
(`EMULATOR_ENDPOINT` en local). En AWS real no se setea endpoint y el SDK usa el de la región.
**Nunca** un `if` que deje el endpoint del emulador cableado en el código desplegado.

## Smoke test (mínimo, después de cada deploy)

```powershell
curl.exe -sI https://<url-publica>          # 200 y headers HSTS / frame-ancestors
# + recorrer el flujo principal en el navegador (o con webapp-testing / Playwright)
```

"Desplegó sin error" no es "funciona": el smoke test recorre el flujo real.

## Reglas

- `main` siempre desplegable. Se despliega desde `main` (o tag de hito), no desde un
  worktree de un minion.
- Después de H4 (freeze) solo se despliegan fixes.
- La demo queda viva hasta el anuncio de ganadores (17-dic).
