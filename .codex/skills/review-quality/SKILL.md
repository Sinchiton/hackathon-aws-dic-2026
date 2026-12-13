---
name: codex-review-quality
description: Gates de verificación y calidad para Codex. Usar al implementar cambios, revisar diffs, decidir qué testear o preparar la respuesta final después de editar código.
---

# Codex Review Quality

## Flujo

1. Delimitar impacto antes de editar: archivos, entry points, configs, migraciones, consumidores.
2. Verificación confiable más angosta primero: compilar, tests enfocados, procesar recursos.
3. Ampliar solo si el riesgo lo justifica.
4. Comparar resultados contra el comportamiento pedido, no solo contra el éxito del comando.
5. En la respuesta final, separar chequeos completados de los no corridos o bloqueados.

## Comandos del proyecto

```text
git diff --check
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --locked          # un cargo a la vez; nunca AWS real
cd web && pnpm typecheck && pnpm test
# deploy y smoke test: solo el orquestador (skill aws-deploy)
```

## Reglas

- Nunca decir que un test, build o lint pasó si no se corrió realmente. Pegar la salida.
- Nunca revertir cambios ajenos para facilitar la verificación.
- Si un check falla: arreglarlo o explicar el gap sin maquillarlo.
- Preferir verificación dirigida sobre suites amplias si el radio de impacto es chico.
- En revisiones, abrir con hallazgos concretos: bugs, regresiones, riesgos de seguridad, tests faltantes.
- Las descargas de dependencias por red pueden requerir aprobación del usuario.

## Heurísticas

- Config de build: correr al menos listado de tareas o build si hay dependencias.
- Código fuente: compilar primero, build completo para más confianza.
- Recursos: inspeccionar rutas y namespaces, después procesarlos.
- Solo docs: consistencia de Markdown y rutas con `git diff --check`.
- Refactors: probar no-regresión con el check preservador de comportamiento más angosto.

## Criterio de salida

Comportamiento acorde al pedido o gap explícito · cobertura de verificación declarada con
precisión · riesgos residuales señalados si la verificación fue parcial.
