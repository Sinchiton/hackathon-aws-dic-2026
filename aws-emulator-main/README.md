# AWS Emulator (no se versiona acá)

El código del emulador **no vive en este repo**: pesa más de 1 GB y es de AWS.

- Repo oficial: https://github.com/aws/aws-emulator (releases con la fidelidad por servicio)
- Guía: https://docs.aws.amazon.com/emulator/latest/userguide/what-is-service.html
- Suite de fidelidad: https://github.com/aws/aws-emulator-evaluation-suite

Para qué lo usamos y cómo: `.claude/skills/aws-emulator-dev/SKILL.md`.
Es solo para testear antes del deploy; el entregable corre en AWS real.

Si querés una copia local para consultar sus `issues/` o los modelos Smithy, descargala
del repo oficial y dejala en esta carpeta: queda ignorada por git (ver `.gitignore`).
