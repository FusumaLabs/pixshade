# pixshade

Per-pixel shaders written once in plain Rust. The CPU runs them as ordinary code
(`pixshade::cpu::render`); rust-gpu compiles the same files to WGSL for the GPU
(`pixshade::gpu::Gpu`, feature `gpu`). No UI toolkit, no design system: pass a five-colour
palette, a size and a time, get BGRA pixels.

```rust
let chain = pixshade::Chain::parse("neon_grid|crt|vignette")?;
let bgra = pixshade::cpu::render(&chain, 1280, 720, 1.5, 1.0, &pixshade::ShaderPalette::cyberpunk());
```

Shaders live in `crates/pixshade/src/shaders/`; the table in `shaders/mod.rs` is the catalogue.
After changing a shader run `just kernels` (needs `cargo install cargo-gpu`) and commit the new
`crates/pixshade/kernels.wgsl`. `just check` runs fmt, clippy and tests (the GPU/CPU parity test
needs an adapter and skips without one).
