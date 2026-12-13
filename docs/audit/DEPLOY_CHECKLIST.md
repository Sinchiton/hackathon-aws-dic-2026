# Checklist para subir VitalGraph a AWS

Lo marcado "tú" lo hace el humano (cuenta, cuotas, credenciales). Nada de esto va al repo.
Estado de cada ítem: `[ ]` pendiente · `[x]` hecho con evidencia en `docs/audit/COSTS.md`.

## A. Cuenta y herramientas (tú)

- [ ] Cuenta AWS nueva con Free plan, MFA en root, usuario/rol de trabajo (no usar root).
- [ ] Budget alarm en US$5 y US$10 (Billing > Budgets). Región única, p. ej. `us-east-1`.
- [ ] Credenciales locales: `aws configure sso` (o `aws configure`). **Nunca** pegarlas en el repo/chat.
- [x] AWS CLI, SAM CLI y gitleaks ya instalados en esta máquina (reiniciá la terminal para que tomen el PATH). `sam validate --lint` OK; `gitleaks` limpio.
- [x] `cargo lambda build --release --arm64 -p vitalgraph-api` compila (11 MB); zig viene del paquete pip `ziglang`.
- [ ] `aws sts get-caller-identity` responde con la cuenta correcta.

## B. SageMaker y Bedrock (tú, con comandos de este repo)

- [ ] Service Quotas: `ml.m5.xlarge for training job usage` >= 1 (por defecto 0; aprobación puede tardar).
- [ ] Rol de ejecución SageMaker con acceso solo al bucket de artefactos (anotar `RoleArn`).
- [ ] Bucket de artefactos privado para el training job.
- [ ] `powershell -File scripts\sagemaker-train.ps1 -Region <r> -RoleArn <arn> -ArtifactsBucket <b>` (verificar antes la
      imagen XGBoost de tu región: ver comentario SIN VERIFICAR en el script). Anotar ARN, estado y costo.
- [ ] Bedrock > Model access: habilitar UN modelo chico de texto en la región; anotar su `modelId`.
      Sin esto el sistema usa la plantilla (la demo funciona igual; se declara en el README).

## C. Deploy único (tú ejecutas, Claude deja listo)

- [ ] `sam validate --lint --template-file infra\template.yaml` sin errores.
- [ ] `powershell -File scripts\deploy.ps1 -Region <r> [-BedrockModelId <id>]` (pide confirmación; hace gates,
      build, deploy, sube `artifacts\model.json` y casos, publica la web e invalida CloudFront, y corre el smoke test).
- [ ] Registrar URL, commit y fecha en `docs/audit/DEPLOYS.md`; recorrer el flujo en ventana privada.

## D. Entrega

- [ ] `gitleaks detect` limpio y repo en público (sin `.env`, sin datos brutos).
- [ ] Video <= 5 min sobre la URL pública (guion en `docs/`), README con limitaciones y atribución ODC-By.
- [ ] Enviar antes de **14-dic-2026 23:59 (UTC-6)**. Después del 17-dic: `scripts\teardown.ps1`.
