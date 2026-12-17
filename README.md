# Parallel Mandelbrot Renderer

**[Explore Mandelbrot in your browser](https://ndalia.github.io/rust-mandelbrot/)**

Click the fractal to zoom toward a point. Use the buttons to zoom out or reset, or focus the canvas and use the arrow keys to pan. The browser demo uses the Rust renderer through WebAssembly.

A Rust graphics project from **Caltech CS 11, Computer Language Lab (Winter 2023)**. It interpolates viewport keyframes, computes the Mandelbrot escape-time colors, renders frames in parallel, and encodes a looping GIF.

![Mandelbrot zoom preview](docs/preview.gif)

## Render

```sh
cargo run --release --locked -- --preview --output preview.gif
cargo run --release --locked -- --output anim.gif
```

The preview produces 60 frames at 160 × 160. The default render produces 300 frames at 500 × 500. Add `--threads` to use the original standard-library thread implementation instead of the default Rayon implementation. Both paths rendered identical preview GIFs in the verification run.

The application and example output are from Neha Dalia's CS 11 Rust coursework, with a small CLI added to make the render modes accessible.

## Build the browser demo

With Rust installed, run:

```sh
rustup target add wasm32-unknown-unknown
./scripts/build-web.sh
python3 -m http.server 8000 --directory build-web
```

Open <http://localhost:8000>. GitHub Pages serves the built files from the `gh-pages` branch.
