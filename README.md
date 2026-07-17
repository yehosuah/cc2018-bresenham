# Bresenham

Implementación en Rust del algoritmo de Bresenham para dibujar líneas en los
ocho octantes utilizando únicamente aritmética entera. Las líneas se dibujan
sobre un framebuffer en memoria y el resultado se exporta como una imagen BMP
de 24 bits.

## Estructura

```text
.
├── Cargo.toml
├── Cargo.lock
├── out.bmp
└── src
    ├── framebuffer.rs
    ├── line.rs
    ├── bmp.rs
    └── main.rs
```

- `framebuffer.rs`: framebuffer, colores y escritura segura de píxeles.
- `line.rs`: método `draw_line(x0, y0, x1, y1)` con Bresenham para todos los
  octantes.
- `bmp.rs`: exportación del framebuffer al formato BMP.
- `main.rs`: genera una demostración con líneas en los ocho octantes.

## Ejecución

```bash
cargo run
```

El programa crea [`out.bmp`](out.bmp) en la raíz del proyecto.

## Verificación

```bash
cargo fmt --check
cargo test
cargo clippy --all-targets --all-features -- -D warnings
```

Las pruebas cubren los ocho octantes, líneas horizontales y verticales, el
caso de un solo punto y el recorte seguro de píxeles fuera del framebuffer.
