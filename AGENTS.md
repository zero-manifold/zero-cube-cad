# AGENTS.md — `zero-cube-cad`

Instrucciones operativas para agentes de código que trabajen en este repositorio.

## Arquitectura y límites

- **Rol:** aplicación CAD paramétrica de escritorio (`eframe` + `egui` + `wgpu`) desacoplada del núcleo geométrico `zero-cube-core`.
- **Módulos clave:**
  - `src/protocol.rs` + `src/backend.rs`: contrato IPC y cliente `SidecarBackend` hacia `zc-server`.
  - `src/viewport.rs` + `src/camera.rs`: pipeline `wgpu` y cámara orbital Z-up.
  - `src/ui.rs` + `src/icons.rs` + `src/theme.rs`: Ribbon, Model Browser, Properties, Timeline, Pie Menu, ViewCube e iconos vectoriales.
  - `src/commands.rs`: catálogo de comandos y *Command Palette* (`Ctrl+K`).
- **Prohibido:** duplicar lógica geométrica B-Rep en `zero-cube-cad` o acoplar la UI directamente a crates internos de `zero-cube-core`.

## Reglas de calidad

- Mantener compatibilidad exacta de `src/protocol.rs` con `zc-protocol` de `zero-cube-core`.
- Respetar los tokens de `src/theme.rs` para modos `Dark` y `Light`.
- Evitar código muerto y mantener warnings de `clippy` en cero (`-D warnings`).

## Flujo Git, PRs y estilo

- **Rama base:** parte de `release/0.1.x` (rama de ciclo activa) y apunta el PR a `release/0.1.x`.
- **Título de PR / commits:** usar *Conventional Commits* (`feat(...)`, `fix(...)`, `docs:`, `ci:`, `chore:`) para que `release-drafter` y el versionado clasifiquen el cambio.
- **Neutralidad:** prohibido citar marcas comerciales o software externo de terceros en commits, PRs, comentarios de código o docs públicos.
- **Documentación:** actualiza `README.md` si agregas funciones o atajos visibles para el usuario.

## Verificación obligatoria

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```
