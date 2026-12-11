# Setup de herramientas — Windows (PowerShell)

Faltantes detectados el 11-dic-2026 (ver `ENTORNO_LAPTOP.md`). Se instalan con `winget`,
que viene con Windows 10. Si un ID falla: `winget search <nombre>`.

## 1. Instalar

```powershell
winget install -e --id Amazon.AWSCLI
winget install -e --id Amazon.SAM-CLI
winget install -e --id Gitleaks.Gitleaks
winget install -e --id GitHub.cli
```

## 2. pnpm (una de las dos)

```powershell
# Opción A: corepack, viene con Node 22 (si da error de permisos: PowerShell como administrador)
corepack enable pnpm

# Opción B: si la A falla
npm install -g pnpm
```

## 3. Verificar (cerrar y reabrir la terminal antes)

```powershell
aws --version        # tiene que ser >= 2.35.0
sam --version
gitleaks version
gh --version
pnpm --version
```

Anotar las versiones en `ENTORNO_LAPTOP.md`.

## 4. Opcional

```powershell
# solo si se usan MCPs de awslabs (uvx)
winget install -e --id astral-sh.uv
```

## Credenciales de AWS — todavía NO

1. Crear la cuenta con **Free plan** y activar **MFA en root**.
2. **Nunca** crear access keys de root.
3. La conexión segura del CLI se configura después (usuario/rol IAM con mínimo privilegio).
   Las credenciales viven en `~/.aws`, nunca en el repo ni en `.env` (`secrets-env`).

## GitHub

```powershell
gh auth login        # GitHub.com -> HTTPS -> login con navegador
gh auth status
```

El repo se crea **privado** y pasa a público recién en la entrega (H5), después de
`gitleaks detect` sobre todo el historial.
