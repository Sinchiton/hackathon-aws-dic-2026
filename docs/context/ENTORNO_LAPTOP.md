# Entorno de desarrollo — laptop principal

Medido el **11-dic-2026** con consultas de solo lectura (CIM/WMI, `wsl --status`,
`--version` de cada herramienta). Volver a medir si cambia algo.

## Hardware y sistema

| Componente | Valor | Impacto en el proyecto |
| --- | --- | --- |
| Equipo | Dell Inspiron 5402 | — |
| CPU | Intel Core i5-1135G7 @ 2.40 GHz, 4 núcleos / 8 hilos | alcanza para TS y para el workspace Rust (un `cargo` a la vez); descarta compilar el emulador desde fuente |
| RAM | 15,7 GB total, **2,6 GB libres** al medir | **máximo 3 minions** en paralelo; no correr builds simultáneos; cerrar el navegador pesado mientras corren |
| GPU | Intel Iris Xe (integrada) | sin ML local: entrenar en SageMaker |
| SO | Windows 10 Home 22H2, build 19045, 64 bits | PowerShell 5.1 + Git Bash |
| Virtualización | hypervisor activo; **WSL2 con Debian** como distro por defecto | el emulador podría correr en WSL sin Docker Desktop (a verificar) |
| Disco físico | SSD NVMe KIOXIA 512 GB, particionado | ver tabla de unidades |

## Unidades

| Unidad | Total | Libre | Nota |
| --- | --- | --- | --- |
| C: | 216 GB | **12 GB** | crítico: WSL y Docker crecen acá. Liberar hasta ≥ 20 GB si se usa WSL |
| D: | 120 GB | **1 GB** | no usar |
| E: (proyecto) | 105 GB | **12 GB** | worktrees acá; limpiar `node_modules`/venv al cerrarlos |
| F: | 35 GB | 15 GB | la que más espacio libre tiene |

`aws-emulator-main/` ocupa 1,4 GB. El zip ya no está.

## Herramientas

| Instalada | Versión |
| --- | --- |
| Python | 3.13.1 |
| Node | 22.13.1 |
| npm | 11.6.2 |
| git | 2.47.0 |
| codex-cli | 0.177.1 |

Comandos de instalación: `SETUP_HERRAMIENTAS.md`.

**Faltan (instalar en H0, con OK del usuario):** rustup (toolchain estable), cargo-lambda
(+ zig para arm64), AWS CLI (≥ 2.35), SAM CLI, gitleaks, gh, pnpm. Docker: no se instala salvo pedido explícito (disco y RAM). uv: solo si se usan
MCPs de awslabs.

## Decisiones que salen de acá

1. Hasta **3 minions** en paralelo (`minion-orchestrator`), pero **un solo `cargo` a la vez**.
   `CARGO_TARGET_DIR` en F: (15 GB libres); limpiar `target/` al cerrar worktrees.
   La imagen de entrenamiento (ECR) no se construye en local sin Docker: ver ADR-0001.
2. Emulador con **timebox de 30 min**: primero paquete precompilado en WSL Debian; si no
   anda, dobles propios para tests y pruebas en AWS real con datos de prueba (`aws-emulator-dev`).
3. **pnpm** en vez de npm: store compartido entre worktrees del mismo disco.
4. Nada de entrenamiento ni de modelos locales: todo en AWS.
