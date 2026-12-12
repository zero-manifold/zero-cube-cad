# Compilación y Pruebas (`zero-cube-cad`)

## 1. Linux (Objetivo principal)

### Requisitos previos
- **Rust (`rustup` / `cargo` stable):** https://rustup.rs
- Drivers gráficos estándar con soporte **Vulkan** o **Mesa**.
- *(Opcional en Debian/Ubuntu si faltan cabeceras de ventana):*
  ```bash
  sudo apt update && sudo apt install -y build-essential pkg-config libxkbcommon-dev libwayland-dev
  ```

### Opción A — Usando el binario precompilado de `zero-cube-core` (`CORE_LOCK.toml`)
```bash
git clone https://github.com/zero-manifold/zero-cube-cad.git
cd zero-cube-cad

# Linux / macOS:
bash scripts/fetch-core.sh
cargo run
```

En Windows (PowerShell), puedes descargar `zc-server.exe` desde `CORE_LOCK.toml` con:
```powershell
.\scripts\fetch-core.ps1
cargo run
```

### Opción B — Compilando ambos repositorios en local
```bash
git clone https://github.com/zero-manifold/zero-cube-core.git
git clone https://github.com/zero-manifold/zero-cube-cad.git

cd zero-cube-core
cargo build --release -p zc-server

cd ../zero-cube-cad
cargo run
```

---

## 2. Windows (Portable Bundle o Compilación Local)

- **Sin compilar en local:** descarga el artefacto `ZeroCubeCAD-nightly-windows-x86_64.zip` desde **Releases** (o ejecuta el workflow `Build Portable Windows Bundle` en **Actions**), descomprime y ejecuta `zero-cube-cad.exe` (incluye `zc-server.exe` al lado).
- **Compilación local:** requiere toolchain MSVC (*Desktop development with C++* / Windows SDK) o MSYS2/MinGW-w64 completo.

---

## 3. Verificación rápida de IPC y UI
- **Ruta personalizada del motor:**
  ```bash
  ZEROCUBE_CORE_BIN=/ruta/a/zc-server cargo run
  ```
- **Prueba directa del sidecar por consola:**
  ```bash
  echo '{"id":1,"command":{"type":"ping"}}' | ./bin/zc-server
  ```
- **Checks de calidad:**
  ```bash
  cargo fmt --all -- --check
  cargo clippy --all-targets -- -D warnings
  cargo test
  ```
