---
name: verify-gates
description: Gates de verificación por niveles antes de commitear o mergear un diff, separando siempre lo verificado de lo no corrido. Usar al revisar el trabajo de un minion, decidir qué validar o preparar la respuesta final tras editar código.
---

# Verify Gates

## Flujo

1. Delimitar el impacto: archivos tocados, entry points, registros, consumidores.
2. Elegir **la verificación más angosta que sea confiable** primero.
3. Ampliar solo si el riesgo lo justifica.
4. Comparar contra el comportamiento pedido — no contra "el comando salió 0".
5. En la respuesta final, separar lo verificado de lo no corrido o bloqueado.

## Niveles

| Nivel | Qué es | Cuándo |
| --- | --- | --- |
| 1 | verificadores estáticos del repo (`scripts/verify-*`) + `git diff --check` | siempre |
| 2 | compilación / tests unitarios | si el diff toca código fuente |
| 3 | ejecución real: arrancar la app, crear el mundo/sesión/DB, correr el flujo | si toca registros, config, wiring, startup |

Completar acá los comandos concretos del proyecto:

```text
Nivel 1: git diff --check
         powershell -NoProfile -File scripts\verify-line-limit.ps1   (tope 300 código / 400 docs)
         gitleaks detect --source . -v
         sam validate --lint                      (si el diff toca infra/template.yaml)
Nivel 2: backend   cargo fmt --all -- --check
                   cargo clippy --workspace --all-targets -- -D warnings
                   cargo test --workspace --locked          (un cargo a la vez)
         frontend  cd web && pnpm typecheck && pnpm test
         modelo    test numérico: logit reconstruido = intercepto + sum(w_i * x_i estandarizado)
Nivel 3: hasta H3 -> flujo completo en local (cargo lambda watch / emulador si cubre el servicio)
         en H4     -> cargo lambda build --release --arm64 + sam deploy + smoke test sobre la URL
                      pública (aws-deploy); Playwright contra esa URL
         G2        -> job SageMaker real: ARN, métricas por clase y checksum del artefacto

Ojo Nivel 3: el emulador tiene fidelidad parcial. Pasar contra el emulador NO prueba que
funcione en AWS real; declararlo así. Antes de culpar al código, mirar
aws-emulator-main/aws-emulator-main/issues/things-that-do-not-work/.
```

## Reglas

- **Nunca decir que un test, build o lint pasó si no se corrió.** Pegar la salida real.
- **No leer `$LASTEXITCODE` de un script que solo hace `exit 1` al fallar**: en éxito
  deja el valor del comando anterior. Leer la línea de resumen del propio script.
- PowerShell 5.1 envuelve stderr de un ejecutable nativo en `NativeCommandError` aunque el
  exit code sea 0: mirar la línea de éxito del build y el código, no el ruido.
- **No marcar un hito terminado con mocks** ni con fixtures presentados como resultados.
- Medir antes de afirmar reducción de costo, latencia o tokens.
- Nunca revertir cambios ajenos para facilitar la verificación.
- Si un check falla: arreglarlo o explicar el gap sin maquillarlo.
- Diff que toca código y solo pasó el nivel 1 → **"verificado parcialmente"**, dicho así.
- En revisiones, empezar por hallazgos concretos: bugs, regresiones, riesgos, tests faltantes.

## Lo que el gate estático NO prueba

Compilar y validar recursos **no ejecuta** el arranque. Las fallas más caras de un
proyecto con registros/plugins/DI son las que el compilador no ve: nombre registrado dos
veces, clase que difiere de otra solo en mayúsculas (Windows las pisa), recurso
referenciado con otro casing, config con propiedad inexistente. Compilan limpio y el
proceso muere al iniciar.

- **Llegar a la pantalla inicial no prueba nada.** Hace falta entrar al flujo real.
- Cada vez que un defecto pase todos los gates, **agregá el verificador que lo habría
  atrapado** a `scripts/verify-*`. Un gate que no aprende es decoración.
- Los logs de ejecución dicen la verdad: crash reports primero, después el log general.

## Criterio de salida

El comportamiento coincide con lo pedido, o el gap está explícito. La cobertura de
verificación está declarada con precisión. Los riesgos residuales, dichos.
