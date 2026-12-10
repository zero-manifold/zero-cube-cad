# ZeroCubeCAD (`zero-cube-cad`)

Aplicación CAD paramétrica 3D de escritorio en Rust (`wgpu` + `egui`), desacoplada del motor geométrico [`zero-cube-core`](https://github.com/zero-manifold/zero-cube-core) mediante Sidecar IPC.

Licencia: **GPL-3.0**.

---

## Primera prueba rápida en Linux

### 1. Requisitos previos
- **Rust (`rustup` / `cargo` stable):** https://rustup.rs
- **Vulkan / Mesa** (drivers gráficos estándar de Linux para `wgpu`).
- *(Opcional en Debian/Ubuntu si faltan librerías de ventana):*
  ```bash
  sudo apt update && sudo apt install -y build-essential pkg-config libxkbcommon-dev libwayland-dev
  ```

---

### 2. Obtener `zero-cube-cad` y el binario `zc-server`

#### Opción A — Usando el binario precompilado (recomendada, sin compilar el core)
```bash
git clone https://github.com/zero-manifold/zero-cube-cad.git
cd zero-cube-cad

mkdir -p bin
curl -fsSL https://github.com/zero-manifold/zero-cube-core/releases/latest/download/zero-cube-core-linux-x86_64.tar.gz \
  | tar -xz -C bin
chmod +x bin/zc-server
```

#### Opción B — Compilando `zero-cube-core` en local (repos lado a lado)
```bash
git clone https://github.com/zero-manifold/zero-cube-core.git
git clone https://github.com/zero-manifold/zero-cube-cad.git

cd zero-cube-core
cargo build --release -p zc-server
cd ../zero-cube-cad
```

---

### 3. Ejecutar `zero-cube-cad`
```bash
cargo run
```

`zero-cube-cad` detecta automáticamente `bin/zc-server` o `../zero-cube-core/target/release/zc-server`.  
Si tienes el binario en otra ruta, puedes indicarlo con:
```bash
ZEROCUBE_CORE_BIN=/ruta/a/zc-server cargo run
```

---

### 4. Qué verificar en esta primera prueba (F01–F05)
1. **Conexión IPC activa:** abajo a la izquierda debe aparecer `Core v0.1.0 (proto 0.1) | IPC: X.XX ms | Tris: 12`.
2. **Geometría paramétrica en vivo:** arrastra `Width (X)`, `Height (Y)` o `Depth (Z)` en el panel izquierdo (`Properties — Box1`) y verifica que el cubo B-Rep se actualiza en tiempo real.
3. **Navegación 3D:**
   - **Órbita:** arrastrar con clic izquierdo o botón medio.
   - **Paneo:** `Shift` + arrastrar.
   - **Zoom:** rueda del ratón.
   - **Vistas rápidas:** botones `ISO`, `TOP`, `FRT`, `RGT` arriba a la derecha.
   - **Modo Zen:** tecla `F12` (oculta paneles laterales).

### 5. Prueba directa del Sidecar IPC por consola (opcional)
```bash
echo '{"id":1,"command":{"type":"ping"}}' | ./bin/zc-server
```
Debe responder un JSON con `"kind":"pong"` y `"protocol_version":"0.1"`.
