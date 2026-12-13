# ZeroCubeCAD (`zero-cube-cad`)

[![CI (App)](https://github.com/zero-manifold/zero-cube-cad/actions/workflows/ci.yml/badge.svg)](https://github.com/zero-manifold/zero-cube-cad/actions/workflows/ci.yml)
[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)](LICENSE)

Aplicación CAD paramétrica 3D de escritorio escrita en **Rust** (`eframe` + `wgpu`), desacoplada del motor geométrico [`zero-cube-core`](https://github.com/zero-manifold/zero-cube-core) mediante comunicación Sidecar IPC.

> **Estado actual:** Fase temprana de desarrollo (`0.1.x`). Ya cuenta con el corte vertical completo en Linux y Windows, renderizado B-Rep en `wgpu` y la base de interfaz paramétrica.

---

## Lo que funciona hoy

- **Motor desacoplado (`SidecarBackend`):** ejecuta `zc-server` como proceso independiente (`stdin/stdout` JSON, `< 0.2 ms` de latencia local), evitando recompilar el núcleo geométrico al iterar la UI.
- **Primitivas paramétricas en vivo:** `Box`, `Cylinder`, `Sphere` y `Cone` (completo o truncado) editables desde el Ribbon, `Properties`, `Ctrl+K` o el *Pie Menu*.
- **Workspace de Boceto 2D (`Croquis`):** selección de plano (`XY`/`XZ`/`YZ`) con alineación de cámara, herramientas `Line`, `Rect`, `Circle`, `Arc` con *snaps*, colores semánticos/glifos (`H`, `V`, `R`, `D`) y cotas editables en vivo (`.` / `,`).
- **Gizmos 3D, HUD numérico y *Ghost Preview* (`Extrude` / `Revolve`):** manipulación directa en viewport con escalera de pasos (`Alt`/`Ctrl` libre), entrada numérica directa, previsualización translúcida (`New Solid` / `Join` / `Cut`) y Property Panel contextual con autocierre al eliminar entidad.
- **Viewport 3D (`wgpu`):** sombreado de caras B-Rep, aristas nítidas, grilla de origen, tríada XYZ dinámica y cámara orbital fluida (`órbita`, `paneo`, `zoom`).
- **ViewCube 3D interactivo:** cubo de orientación en tiempo real con clic directo a `TOP`, `FRT`, `RGT`, `BCK`, `LFT` e `ISO`.
- **Interfaz industrial (`Slate Dark` / `Light`) y Perfiles (`LayoutPreset`):** barra de menús clásica (`File`, `Edit`, `View`, `Insert`, `Tools`, `Window`, `Help`), ventana de **Preferencias (`Ctrl+,`)** para cambiar entre disposiciones (`In3D`, `SW3D`, `F3D`, `OS3D`, `NX3D`, `B3D`), pestañas de Workspace (`Agentic`, `Croquis`, `Operaciones`, `Superficies`, `Chapa`, `Estructuras`, `Mesh`, `AM (3D Print)`, `CAM`, `Electrical`, `Drawing`, `Render`), barra lateral de herramientas en viewport (**`T`**) y panel `Properties` (**`N`**).
- **Productividad:**
  - **`Ctrl+K`:** *Command Palette* para buscar y ejecutar comandos por teclado.
  - **`Q` o clic derecho en viewport:** *Radial Pie Menu* contextual bajo el cursor.
  - **`Ctrl+Z` / `Ctrl+Y`:** historial *Undo / Redo* en memoria.
  - **`Ctrl+S` / `Ctrl+O`:** guardado y carga de proyectos `.zcc` (contenedor ZIP con JSON + metadata).
  - **`F12`:** *Zen Mode* para despejar paneles laterales.

---

## Estructura del proyecto

```text
zero-cube-cad/
├── CORE_LOCK.toml        # Versión y checksum del binario de zero-cube-core
├── docs/BUILDING.md      # Guía de compilación y pruebas (Linux / Windows)
└── src/
    ├── backend.rs        # trait CoreBackend + cliente Sidecar IPC
    ├── camera.rs         # Cámara orbital Z-up y proyección de ejes
    ├── commands.rs       # Catálogo de comandos y Command Palette (Ctrl+K)
    ├── feature_op.rs     # Gizmos 3D, HUD flotante, Property Panel y ghost preview
    ├── icons.rs          # Iconos vectoriales isométricos y ViewCube 3D
    ├── protocol.rs       # Contrato de mensajes compartido con zc-protocol
    ├── theme.rs          # Tokens de tema Slate Dark / Light
    ├── ui.rs             # Ribbon, Model Browser, Properties, Pie Menu, Timeline
    ├── viewport.rs       # Pipeline wgpu (mallas, aristas, grilla)
    └── main.rs           # Loop principal y manejo de entrada
```

---

## Primeros pasos y descargas

- **Builds diarios (*Pre-release*):** disponibles en la pestaña [**Releases**](https://github.com/zero-manifold/zero-cube-cad/releases) (paquete portátil para Windows con `zc-server.exe` incluido y binario Linux).
- **Compilar y probar en local:** consulta [**docs/BUILDING.md**](docs/BUILDING.md).
- **Cómo contribuir (humanos y agentes):** consulta [**CONTRIBUTING.md**](CONTRIBUTING.md) y [**AGENTS.md**](AGENTS.md).

---

## Licencia

Distribuido bajo **GNU General Public License v3.0** ([`LICENSE`](LICENSE)).
