---
name: secrets-env
description: Manejo de secretos y configuración - todo en .env nunca commiteado, .env.example versionado, roles IAM en AWS, escaneo con gitleaks y respuesta ante una filtración. Usar al agregar configuración, credenciales o variables, antes de cada push y siempre que el repo vaya a ser público.
---

# Secrets y .env

El repo **va a ser público** (lo exige la hackathon). Todo lo que se commitee, aunque se
borre después, queda en el historial.

## Reglas

1. Toda configuración variable y todo secreto va en `.env` (ignorado por git).
2. `.env.example` sí se commitea: mismas claves, **sin valores**, con un comentario por clave.
3. Agregar una variable = actualizar `.env.example` en el mismo commit.
4. En AWS **no hay access keys en el código**: las Lambdas usan su rol IAM. El frontend no
   llama a AWS con credenciales; llama a nuestra API.
5. En local, credenciales de AWS por perfil (`AWS_PROFILE`, en `~/.aws`), no en `.env`.
6. Los minions nunca reciben secretos en el brief. Si una tarea necesita uno, usan la
   **clave** de `.env.example` y el orquestador la completa en local.
7. Nada de secretos en logs, en mensajes de commit, en issues ni en el video.

## Gate antes de cada push

```powershell
git check-ignore .env            # debe imprimir .env
gitleaks detect --source . -v    # debe terminar sin hallazgos
```

Además: activar en GitHub **secret scanning + push protection** del repo.

## Si algo se filtra

1. **Rotar primero**: desactivar la key en IAM o en el proveedor. Borrar el commit no alcanza.
2. Revisar CloudTrail y la facturación por uso no reconocido.
3. Recién después limpiar el historial, y registrar el incidente en `docs/audit/SECURITY.md`.
