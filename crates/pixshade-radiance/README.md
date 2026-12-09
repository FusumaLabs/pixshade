# pixshade-radiance

[![crates.io](https://img.shields.io/crates/v/pixshade-radiance.svg)](https://crates.io/crates/pixshade-radiance)
[![docs.rs](https://img.shields.io/docsrs/pixshade-radiance)](https://docs.rs/pixshade-radiance)

Radiance cascades, on the GPU when there is one and the CPU when not: 2D light with soft shadows, light round corners and lit rims, from lights, walls and coloured
glow in a `Scene`, solved in a few passes (Osborne and Sannikov, [arXiv:2408.14425](https://arxiv.org/abs/2408.14425)).

No toolkit, no theme: a grid of cells in, the light at every pixel out (`Vec<Vec3>`, linear). One small dependency
(`pixshade-math`, the vector type); the GPU is the feature `gpu`. It runs on one core where there are no threads (wasm) and on all
of them where there are.
Part of the [pixshade](https://github.com/FusumaLabs/pixshade) family; `pixshade` re-exports it as `pixshade::radiance`.

```sh
cargo add pixshade-radiance
```

```rust
use pixshade_radiance::{vec3, Cascades, Cell, Scene, Solver};

let mut scene = Scene::new(96, 96);
scene.fill_disc(20.0, 48.0, 5.0, Cell::light(vec3(1.0, 0.8, 0.4)));
scene.fill_rect(46.0, 24.0, 50.0, 72.0, Cell::wall());

// Keep the solver: after the first solve it asks for no memory.
let mut solver = Solver::new();
let light = solver.solve(&scene, &Cascades::default());
assert_eq!(light.len(), 96 * 96);
```

`picture(&scene, &light, exposure)` turns the light into RGB bytes; `reference(&scene, rays)` is the slow brute force the
tests measure against.

## What it costs

The default is the cheapest solve that is right; what costs more is asked for. One thread, a kept `Solver`, a laptop:

| `Cascades` | 48 x 48 | 96 x 96 | 192 x 192 | error against brute force |
|---|---|---|---|---|
| default | 0.7 ms | 3.6 ms | 13 ms | 6 % |
| `spacing: 2` | 0.2 ms | 1.0 ms | 3.7 ms | 15 % |
| `merge: Merge::Bilinear` | 3.3 ms | 15 ms | 50 ms | 4 % |

* `Merge::Bilinear` is the paper's bilinear fix: fainter rings round a lamp and no light through a wall one pixel thin.
* `ambient` is light that comes in from beyond the edge of the scene.
* `Solver::with_threads(1)` keeps a solve on the thread that calls it (a UI frame); `0` is one per core.

## On the GPU

With the feature `gpu`, `Solver::new()` solves on the GPU (wgpu) when there is a real adapter and the scene has at least
`GPU_MIN_PIXELS` (96 x 96) pixels, and on the CPU otherwise or when the GPU fails: you do not choose, and the picture is the
same either way. `Solver::with_threads(n)` is the CPU for a host that wants it (a UI frame that must not wait). The solver is one
Rust source (`trace.rs`) that the CPU runs and rust-gpu compiles to WGSL, and the tests solve the same scenes on both.

| default layout, ms | 96 x 96 | 192 x 192 | 384 x 384 | 768 x 768 |
|---|---|---|---|---|
| CPU, all cores | 0.95 | 2.2 | 8.2 | 29 |
| GPU | 0.68 | 1.5 | 4.3 | 14.9 |

`merge: Merge::Bilinear` gains more: 2.4 ms against 1.2 ms at 96 x 96 and 95 ms against 20 ms at 768 x 768.

Measure your own machine with `cargo run --release --example radiance_bench -p pixshade-radiance`. The crate docs explain
the algorithm, its artefacts and what rust-gpu gets wrong.

## License

MIT
