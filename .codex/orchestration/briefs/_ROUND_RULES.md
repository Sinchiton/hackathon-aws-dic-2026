# Reglas de la ronda r001 (leer primero)

- Producto: VitalGraph AI, Reto 1. Contratos y alcance: E:\PROYECTOS\PORTAFOLIO\HackathonAws\specs\MVP.md
- Instrucciones de agentes: E:\PROYECTOS\PORTAFOLIO\HackathonAws\AGENTS.md (incluye tope de líneas).
- **Tope: 300 líneas por archivo de código, 400 en docs.** Reportá `wc -l` de cada archivo tocado.
- Todo en UTF-8. Rutas absolutas del repo principal para leer; escribir SOLO en tu worktree.
- Un solo `cargo` a la vez: usá `cargo check -p <crate>`. No toques `Cargo.toml` raíz ni `Cargo.lock`.
- Sin descargas de red, sin instalar herramientas, sin recursos AWS, sin credenciales.
- Solo datos públicos o sintéticos etiquetados. Nunca PII.
- No `git add`/`commit`/`merge`/`rebase`. Dejá todo en el working tree.
- Mensajes clínicos: sin diagnóstico ni tratamiento; "no detectado" no es "sano".

## Rust (ronda r002)

- El workspace ya existe (`Cargo.toml` raíz, crates `vitalgraph-<x>`). **No edites `Cargo.toml`
  raíz ni `Cargo.lock`.** Las dependencias de tu crate ya están declaradas en su `Cargo.toml`;
  si necesitás otra, reportalo como BLOCKED.
- `CARGO_TARGET_DIR` ya viene fijado a un target compartido: no lo cambies. Los builds se
  serializan solos; paciencia.
- Validá con `cargo fmt -p <crate> -- --check`, `cargo clippy -p <crate> --all-targets -- -D warnings`
  y `cargo test -p <crate>`. Pegá la salida real.
- Prohibido inventar constantes clínicas: todo umbral va como parámetro con un default
  documentado como "valor de ingeniería, no clínico".
