# AGENTS.md — HackathonAws

Antes de editar en un worktree asignado:

```powershell
Get-Location
git rev-parse --show-toplevel
git branch --show-current
git status --short --branch
git worktree list
```

Si el contexto no coincide con la tarea asignada, **detenerse y reportar**.

## Reglas duras

1. Una tarea = una rama exclusiva `feature/*` o `bugfix/*` = un worktree = un agente.
2. `develop` recibe merges `--no-ff`. `main` solo hitos estables.
3. No modificar: `aws-emulator-main/`, ramas ajenas ni cambios preexistentes.
4. Prohibido `git reset --hard`, `git checkout --`, `git clean` y borrar cambios ajenos.
5. **El minion no hace `git add`, `git commit`, `merge` ni `rebase`.** Deja todo en el
   working tree y reporta: archivos exactos, evidencia, verificaciones, riesgos, bloqueos.
6. El orquestador revisa el diff completo, verifica, commitea y mergea.
7. No afirmar compilación, tests ni paridad sin pegar la salida real del comando.
8. No ejecutar migraciones ni tocar infraestructura compartida sin autorización.
9. No poner credenciales ni datos reales de AWS en archivos ni logs. Apuntar al emulador.
10. El emulador no es producción ni sirve para probar seguridad: no sacar conclusiones de
    seguridad a partir de él.

## Evidencia

- Fuente de verdad del comportamiento AWS: documentación oficial de AWS + el contrato
  Smithy en `aws-emulator-main/aws-emulator-main/services/service-*/smithy-model/`.
- Solo guía (puede tener errores): el comportamiento del emulador. Si difiere de AWS real,
  gana AWS y la diferencia se registra en `docs/audit/`. Los gaps conocidos están en
  `aws-emulator-main/aws-emulator-main/issues/things-that-do-not-work/`.
- Contexto de la hackathon (bases, criterios, idea elegida): `docs/context/`.
- Las decisiones y discrepancias se registran en `docs/audit/`.
