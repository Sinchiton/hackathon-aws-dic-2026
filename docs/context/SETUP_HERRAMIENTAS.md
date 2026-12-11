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

## Credenciales de AWS — todavía NO (se hace en H0)

Plan acordado (no se ejecutó nada todavía):

1. **Una sola cuenta nueva** con el **Free plan**, creada por una persona. Solo sirve si
   nunca tuvieron cuenta con ese email: el Free plan es para clientes nuevos.
2. No crear varias cuentas para juntar créditos y **no unirla a una AWS Organization**
   (la pasa a plan pago y pierde los créditos).
3. Activar **MFA en root** y **nunca** crear access keys de root.
4. Crear **un usuario IAM por persona** (con MFA) y usar siempre esos, no el root.
5. En la consola, completar las actividades de **"Explore AWS"** para desbloquear hasta
   US$100 más de crédito.
6. Probar una llamada mínima a cada servicio del reto (`aws-cost-guard`) y anotarlo en
   `docs/audit/COSTS.md`.
7. La conexión del CLI se configura después, con el usuario IAM. Las credenciales viven en
   `~/.aws`, nunca en el repo ni en `.env` (`secrets-env`).

## GitHub

```powershell
gh auth login        # GitHub.com -> HTTPS -> login con navegador
gh auth status
```

El repo se crea **privado** y pasa a público recién en la entrega (H5), después de
`gitleaks detect` sobre todo el historial.
