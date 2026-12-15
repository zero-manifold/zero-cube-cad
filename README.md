# ZeroCube CAD

**Modelador CAD 3D paramétrico multiplataforma en Rust.**

[Releases](https://github.com/zero-manifold/zero-cube-cad/releases) • [Compilación](docs/BUILDING.md) • [Contribuir](CONTRIBUTING.md) • [Guía para Agentes](AGENTS.md) • [Issues](https://github.com/zero-manifold/zero-cube-cad/issues)

---

## Qué es ZeroCube CAD

ZeroCube CAD es una aplicación de diseño mecánico e ingeniería 3D construida en Rust sobre GPU (`wgpu`). Combina un flujo paramétrico clásico —croquis 2D con restricciones, árbol de operaciones y sólidos B-Rep exactos— con un espacio de trabajo asistido por agentes para acelerar el diseño y la validación.

* **Del croquis 2D al sólido 3D:** Dibuja sobre planos de referencia (`Alzado`, `Planta`, `Vista lateral`) con proyección 3D, restricciones geométricas y operaciones de extrusión, revolución, chaflán, filete y vaciado.
* **Espacios de trabajo unificados:** Flujo organizado por pestañas para **Diseño**, **Ensamble**, **Dibujo**, **Render**, **Simulación**, **Animación** y **Fabricación**.
* **Asistencia Agentic integrada:** Panel transversal para dar instrucciones en lenguaje natural, inspeccionar en vivo las herramientas que usa el agente y revisar la consola de llamadas al núcleo y MCP.
* **Multiplataforma y Web:** Funciona de forma nativa en Windows y Linux, y cuenta con soporte experimental en navegador mediante WebAssembly (`wasm32` / WebGPU).
* **Exportación industrial:** Genera archivos STEP, STL y 3MF listos para manufactura e impresión 3D.

---

## Instalación y descargas

* **Binarios precompilados:** Descarga la versión más reciente o las compilaciones diarias (*nightly*) desde [Releases](https://github.com/zero-manifold/zero-cube-cad/releases).

---

## Inicio rápido desde código fuente

Asegúrate de tener instalado **Rust** y el servidor de [ZeroCube Core](https://github.com/zero-manifold/zero-cube-core):

```bash
git clone https://github.com/zero-manifold/zero-cube-cad.git
cd zero-cube-cad
cargo run --release
```

Para instrucciones detalladas de compilación en Windows, Linux o Web (`wasm32`), consulta la [guía de compilación](docs/BUILDING.md).

---

## Contribuir y reportar problemas

¿Quieres colaborar con código, interfaz o pruebas? Revisa [CONTRIBUTING.md](CONTRIBUTING.md) para conocer el flujo de ramas y Pull Requests.

Para reportar un fallo, abre un issue en [GitHub Issues](https://github.com/zero-manifold/zero-cube-cad/issues) indicando tu sistema operativo, GPU/driver gráfico, versión de ZeroCube CAD y capturas si es visual.

---

## Licencia

- **Código fuente:** `GPL-3.0-only` — consulta [LICENSE](LICENSE).
- **Marca, logo e iconos propios:** consulta [BRAND_AND_ARTWORK_LICENSE.md](BRAND_AND_ARTWORK_LICENSE.md).
