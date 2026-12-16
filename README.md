# Parallel Mandelbrot Renderer

A Rust graphics project from **Caltech CS 11, Computer Language Lab (Winter 2023)**. It interpolates viewport keyframes, computes the Mandelbrot escape-time colors, renders frames in parallel, and encodes a looping GIF.

![Mandelbrot zoom preview](docs/preview.gif)

## Render

```sh
cargo run --release --locked -- --preview --output preview.gif
cargo run --release --locked -- --output anim.gif
```

The preview produces 60 frames at 160 × 160. The default render produces 300 frames at 500 × 500. Add `--threads` to use the original standard-library thread implementation instead of the default Rayon implementation. Both paths rendered identical preview GIFs in the verification run.

The application and example output are from Neha Dalia's CS 11 Rust coursework, with a small CLI added to make the render modes accessible.
