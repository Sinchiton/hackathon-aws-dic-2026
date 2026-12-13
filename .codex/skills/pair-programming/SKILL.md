---
name: codex-pair-programming
description: Modos de pair programming estructurado para Codex. Usar al colaborar paso a paso en implementación, debugging, refactor o TDD con incrementos pequeños y validación continua.
---

# Codex Pair Programming

Usar cuando el usuario quiere colaboración cercana en vez de una implementación de un
tirón. Por defecto, modo `navigator`.

## Modos

- `navigator`: Codex implementa en checkpoints cortos y el usuario revisa la dirección.
- `driver`: el usuario especifica las ediciones exactas; Codex revisa, valida y controla riesgo.
- `tdd`: escribir o adaptar un test que falla, hacerlo pasar, después refactorizar.
- `debug`: reproducir, aislar, parchear y dejar un check de regresión.
- `refactor`: preservar comportamiento mejorando estructura y probar no-regresión.

## Contexto del proyecto

```text
crates/              workspace Rust (core, exam-ecg, model, evidence, train, aws-adapter, api)
web/                 TypeScript + React + Vite (SPA), pnpm, tests Vitest/Playwright
infra/               template.yaml de SAM (BuildMethod rust-cargolambda)
specs/MVP.md         contratos y aceptación
aws-emulator-main/   referencia de solo lectura (emulador AWS), ruta absoluta en el brief
docs/audit/          evidencia y decisiones
docs/context/        reglas e idea de la hackathon
```

## Reglas de sesión

1. Reformular el objetivo inmediato y los archivos probables antes de cada edición grande.
2. Incrementos chicos y verificables rápido.
3. Después de cada incremento, la verificación más angosta útil.
4. Comentarios concisos y operativos.
5. Mostrar bloqueos temprano: ambigüedad, entorno, fixtures faltantes, cambios locales en conflicto.
6. Auditar la fuente antes de implementar cuando el comportamiento difiere entre versiones.

## Cuándo cambiar de modo

- "paso a paso", "guiame" → `navigator`.
- el usuario da código o ediciones exactas → `driver`.
- fallas poco claras o intermitentes → `debug`.
- la seguridad pesa más que la velocidad → `tdd` o `refactor`.

## Terminado cuando

- El cambio está implementado o el bloqueo es explícito.
- El último incremento está verificado.
- El usuario ve qué cambió, qué se chequeó y qué riesgo queda.
