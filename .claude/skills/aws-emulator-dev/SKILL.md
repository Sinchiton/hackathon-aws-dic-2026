---
name: aws-emulator-dev
description: Levantar y usar el AWS Emulator local como entorno de prueba, con AWS real como fuente de verdad y registro honesto de gaps de fidelidad. Usar al probar cualquier servicio AWS, al diagnosticar un fallo contra el emulador o al decidir si algo "funciona".
---

# AWS Emulator Dev

Reemplaza al `reference-port` del kit original: acá no se porta nada, se **construye contra
un emulador que no es AWS**.

**Rol: solo testear antes del deploy.** El entregable de la hackathon vive en AWS real
(`aws-deploy`). El emulador sirve para iterar rápido y gratis sobre la lógica que llama a
AWS; si un servicio no está o tiene un gap conocido, se prueba directo en AWS con datos de
prueba (respetando `aws-cost-guard`). Seguridad nunca se prueba acá.

## Las dos referencias

| Rol | Es | Autoridad |
| --- | --- | --- |
| **Fuente de verdad** | documentación oficial de AWS + modelo Smithy del servicio | total |
| **Entorno de prueba** | `aws-emulator-main/` corriendo local | ninguna: fidelidad parcial |

Si el emulador contradice a AWS, **gana AWS** y la diferencia se registra en
`docs/audit/EMULATOR_GAPS.md`. "Pasa en el emulador" nunca se reporta como "funciona en AWS".

## Timebox en H0: 30 minutos

En la laptop **no hay Docker** y el disco está justo (`docs/context/ENTORNO_LAPTOP.md`).
Orden:

1. Paquete precompilado dentro de **WSL Debian** (ya instalado), si la guía oficial lo
   ofrece para Linux. Verificar en la guía antes de instalar.
2. Si no anda en 30 min: tests con dobles propios (traits en `aws-adapter`, backend Rust:
   `moto` no aplica) y pruebas puntuales en AWS real con datos de prueba (`aws-cost-guard`).
3. Docker Desktop: solo si el usuario lo pide.

No se pierde más tiempo que eso: el emulador ayuda, pero no es un entregable.

## Hechos verificados (README/AGENTS del emulador)

- Sirve HTTPS en `127.0.0.1:9297`, cert **autofirmado**. Health: `GET /__admin/health`.
  Puerto: `EMULATOR_DATA_PORT` o `-p`.
- Build desde fuente: **solo Linux** (x86_64/aarch64), ~100 GB de `target/`. En Windows:
  **Docker**. No compilarlo acá.
- Sin cuenta AWS ni costo. Verifica firmas de request. No es para producción ni para
  probar seguridad.
- Telemetría **on por defecto**: `EMULATOR_TELEMETRY=off` o `--telemetry off`.
- Un crate por servicio: `services/service-<name>/` con `smithy-model/` y `src/ops/`.
- Gaps conocidos: `issues/things-that-do-not-work/` (y `things-that-now-work/`).
- No aceptan PRs: no se edita el emulador, se rodea o se documenta el gap.

## Alcance para VitalGraph (a confirmar en H0)

Existen crates para `sagemaker`, `bedrockruntime`, `ecr`, `s3`, `lambda`, `apigatewayv2` y
`cloudfront` en `aws-emulator-main/aws-emulator-main/services/`, pero **que exista el crate no
prueba que la operación esté implementada** (el resto responde 501). Verificar en `src/ops/` y
en `issues/things-that-do-not-work/` operación por operación antes de apoyarse en ella. Un
training job de SageMaker no ejecuta tu contenedor en un emulador: **G0 y G2 se prueban en
AWS real**. Con aws-sdk-rust, apuntar el cliente a `https://127.0.0.1:9297` por configuración
(`EMULATOR_ENDPOINT` desde `.env`) y confiar en el cert autofirmado solo en local.

## Antes de usar un servicio

1. ¿Existe `services/service-com-amazonaws-<x>-*`? Buscar por alias.
2. Leer sus entradas en `issues/things-that-do-not-work/`. Si la operación que necesitamos
   está ahí, **decidirlo antes de diseñar sobre ella** (alternativa o mock propio).
3. Operaciones con handler en `src/ops/` = implementadas; el resto responde 501
   (`scaffolded.rs`). Un 501 es el emulador, no nuestro bug.

## Límite: no sirve para estimar

El emulador no mide costo, latencia, cold start, throttling ni cuotas, y sus servicios `pricing`/`budgets` devuelven datos almacenados.
Estimar con la calculadora de AWS y medir en AWS real (detalle en `docs/audit/EMULATOR_GAPS.md`).

## Procedimiento al fallar algo contra el emulador

1. ¿Es 501 / está en `things-that-do-not-work`? -> gap del emulador, registrar y rodear.
2. Si no: reproducir con el AWS CLI mínimo antes de culpar al SDK o a nuestro código.
3. Registrar en `docs/audit/EMULATOR_GAPS.md`: servicio, operación, esperado (doc AWS),
   observado, workaround.

## Cableado del SDK

Apuntar el SDK/CLI al endpoint del emulador por variables de entorno y confiar en su cert
autofirmado. Los nombres exactos de variables están en la guía oficial
(`point-sdk-to-emulator`); **verificarlos ahí y pegarlos acá cuando se confirmen**:

```text
endpoint:  https://127.0.0.1:9297
variables: (completar tras verificar en la guía)
```

## Skill oficial de AWS

El README del emulador documenta: `aws agent-toolkit add-skill --skill-name aws-emulator
--region us-east-1` (requiere AWS CLI >= 2.35.0). Instalarlo con OK del usuario.
