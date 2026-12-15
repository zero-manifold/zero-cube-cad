# Guía de contribución (`zero-cube-cad`)

¡Gracias por contribuir a `zero-cube-cad`! Este repositorio implementa la aplicación CAD paramétrica de escritorio (`eframe` + `wgpu`) conectada por Sidecar IPC a `zero-cube-core`.

---

## 1. Flujo de ramas y Pull Requests

- **Rama activa del ciclo:** abre tus ramas y apunta tus Pull Requests a la rama `release/0.X.x` activa (actualmente **`release/0.1.x`**, en transición a **`release/0.2.x`**), **no** directamente a `main`.
- **Formato del título del PR (*Conventional Commits*):**
  - `feat(scope): ...` — nueva funcionalidad de UI, viewport o comando (*minor* en `0.X.x`).
  - `fix(scope): ...` — corrección de bug (*patch*).
  - `docs: ...` / `ci: ...` / `chore: ...` — documentación, CI o mantenimiento.
  - Añade la etiqueta **`breaking`** en el PR si rompes compatibilidad de archivos, configuración o contrato IPC con `zero-cube-core` (esto evita el auto-merge y exige revisión explícita).
- **Revisión:** los PRs de colaboradores externos pasan por CI (Linux y Windows), revisión automática y aprobación manual de un mantenedor.

---

## 2. Reglas de código y licencia

- **Licencia (`GPL-3.0`):** todo código aportado debe ser propio o compatible con GPLv3. Está prohibido copiar código propietario o de licencias incompatibles.
- **Licencia y autoría:** toda contribución debe ser original, seguir la nomenclatura del proyecto y ser compatible con `GPL-3.0`.
- **Separación `core` / `cad`:** la lógica geométrica B-Rep, booleanas y teselado viven en `zero-cube-core`. `zero-cube-cad` solo gestiona UI, cámara, comandos, estado local y renderizado `wgpu`.
- **Consistencia visual:** usa los tokens de `src/theme.rs` (`Slate Dark` / `Light`), evita colores fijos fuera de tema y registra acciones nuevas en `src/commands.rs` cuando aplique.

---

## 3. Verificación antes de subir

Ejecuta antes de abrir el PR:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Para detalles de compilación y empaquetado con `zc-server`, consulta [docs/BUILDING.md](docs/BUILDING.md).
