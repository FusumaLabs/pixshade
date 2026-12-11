<div align="center">

# 🎨 pixshade

**Per-pixel shaders, written once in Rust.**<br>
Run them on the CPU as plain code, on the GPU as WGSL, or on a microcontroller with no allocator.

[![crates.io](https://img.shields.io/crates/v/pixshade.svg)](https://crates.io/crates/pixshade)
[![docs.rs](https://img.shields.io/docsrs/pixshade)](https://docs.rs/pixshade)
[![CI](https://github.com/FusumaLabs/pixshade/actions/workflows/ci.yml/badge.svg)](https://github.com/FusumaLabs/pixshade/actions/workflows/ci.yml)
![no_std](https://img.shields.io/badge/no__std-ready-blue)
![license](https://img.shields.io/badge/license-MIT-green)

<img src="https://raw.githubusercontent.com/FusumaLabs/pixshade/main/docs/sheet.png" alt="Twelve pixshade shaders rendered on the CPU: a synthwave grid, plasma, digital rain, a meadow, a night city, a desert and hyperspace patterns" width="100%">

<sub>Twelve of the 267 shaders, rendered on the CPU by `pixshade sheet`.</sub>

</div>

---

## ✨ Why pixshade

|  |  |
|---|---|
| 🦀 **One source** | A shader is a Rust function. The CPU runs it as it is; [rust-gpu](https://github.com/Rust-GPU/rust-gpu) compiles the same file to WGSL. A test checks that the two agree. |
| 🖼️ **No toolkit** | No UI framework, no design system. Give it a five-colour palette, a size and a time; get BGRA pixels. |
| 🔗 **Chains** | A *chain* is one generator followed by post effects: `neon_grid\|crt\|vignette`. |
| ⚡ **Automatic GPU** | `Renderer` uses the GPU when there is one and falls back to the CPU when there is not, or when it fails. |
| 🔌 **`no_std`** | The shader functions need no allocator. Take only the families you draw, one cargo feature each. |
| 🔒 **Typed** | `Generator` and `Effect` are enums: a wrong name does not compile. |

## 🚀 Quick start

```sh
cargo add pixshade                    # CPU
cargo add pixshade --features gpu     # plus the wgpu runner
```

```rust
use pixshade::{Effect, Generator, ShaderPalette, cpu};

let chain = Generator::NeonGrid.then(Effect::Crt).then(Effect::Vignette);
let bgra = cpu::render(&chain, 1280, 720, 1.5, 1.0, &ShaderPalette::cyberpunk());
assert_eq!(bgra.len(), 1280 * 720 * 4);
```

Strings work too, for config files and the command line: `Chain::parse("neon_grid|crt|vignette")?`.

GPU first, CPU when there is none:

```rust
use pixshade::{Chain, Family, Renderer};

let mut renderer = Renderer::new();
let chain = Chain::parse("gh_meadow|film_grain")?;
let bgra = renderer.render(&chain, 320, 180, 0.0, 1.0, &Family::Ghibli.palette());
assert_eq!(bgra.len(), 320 * 180 * 4);
# Ok::<(), pixshade::ChainError>(())
```

> A pipeline takes 40 to 180 ms to compile the first time a shader is used on the GPU.
> `Gpu::warm_chain` compiles in the background and `Gpu::is_ready` tells you when, so a UI keeps
> its old picture instead of stalling a frame. `PIXSHADE_GPU=0` pretends there is no GPU.

## 🎞️ The catalogue

**267 shaders**: 145 generators (they make a picture) and 122 post effects (they change one).

| Family | Feature | Look |
|---|---|---|
| 🌆 Cyberpunk | `cyberpunk` | neon grids, night cities, holograms |
| 🟩 Matrix | `matrix` | digital rain, glyph fields |
| 📟 Retro terminals | `retro` | CRT, VHS, phosphor, DOS, C64 |
| 👾 Pixel art | `pixel` | platformer skies, caves, Game Boy, dithering |
| 🌌 Cosmic & nature | `nature` | stars, plasma, deserts, ice |
| 🍃 Ghibli | `ghibli` | meadows, valleys, windmills, hand-drawn clouds |
| 🔮 DMT hyperspace | `dmt` | sacred geometry, mandalas, kaleidoscopes |
| 🎛️ Material 3 | `material3` | blobs, ripples, waves |
| 👻 Ghostty | `ghostty` | terminal backgrounds |

Start with the generators `plasma`, `neon_grid`, `digital_rain`, `starfield`, `gh_meadow`, `platformer_sky`
and the post effects `crt`, `vhs`, `bloom`, `gameboy`, `vignette`, `dither`.
`catalog()` lists everything, `groups` sorts it for a gallery, and `presets` are ready-made chains with a palette.
See them all with `cargo run --example list` or `pixshade list`.

<details>
<summary><b>Theme shaders</b>: backgrounds and foregrounds translated from AGSL themes</summary>

Cyberpunk, Blade Runner, Matrix, Moebius, Ghibli, Jedi, Dune, Synthwave, Winter, Noir, Expedition 33,
Lunar New Year, Celestial, a pixel sky, a blocky sky and Retro Terminal were translated from AGSL to Rust and
filed in the family they look like. A background is a generator (`moebius_desert`, `ghibli_valley`,
`blade_city`, `jedi_battle`); a foreground is a post effect (`winter_snow_front`, `matrix_rain_front`,
`retro_crt_green`). They keep their own colours and ignore the palette.

What an app would compute from its interface or clock is fixed: a two-minute day drives the hour and daylight,
the weather is clear (rain and snow are variants), tiles are six cards. Title and screen effects act on the
whole picture.

</details>

## 🧱 Typed shaders

```rust
use pixshade::{Effect, Family, Generator};

assert_eq!(Generator::from_id("neon_grid"), Some(Generator::NeonGrid));
assert_eq!(Generator::NeonGrid.family(), Family::Cyberpunk);
assert!(Generator::of(Family::Ghibli).count() > 0);
let _ = Effect::Crt.info();
```

Every variant has `info()`, `name()`, `desc()`, `family()`, `from_id` and `of(family)`. The enums are generated
from the catalogue (`just enums`) and a test fails while they are stale.

## 🔌 `no_std`: shaders on a microcontroller

Turn off the default `std` feature, turn on `libm`, and the crate builds for bare metal. The quality gate
compiles it for `thumbv7em-none-eabihf` on every run.

```toml
# only the looks this firmware draws
pixshade = { version = "0.4", default-features = false, features = ["libm", "retro", "matrix"] }
```

A family you leave out takes its shaders, its `Generator` and `Effect` variants and its catalogue entries with it.

```rust,ignore
// pixel by pixel, no allocation
let rgb = Generator::NeonGrid.info().generate(uv, &ctx);
```

| Layer | Needs | You get |
|---|---|---|
| core | `libm` | the shaders, `Generator`, `Effect`, `Info`, `by_id`, `Info::apply` |
| `std` (default) | an allocator | chains, `catalog()`, presets, groups, the CPU and GPU renderers, radiance |
| `gpu` | `std` and wgpu | the GPU runner behind `Renderer` |

## 🖼️ In a host that draws with wgpu

A host that already has a `wgpu::Device` shares it and samples the picture as a texture. Nothing is read back.

```rust,ignore
use pixshade::{gpu::Gpu, Chain, ShaderPalette};

let mut gpu = Gpu::with_device(device.clone(), queue.clone(), "my host");
let chain = Chain::parse("neon_grid|crt").unwrap();
let texture = gpu.draw(&chain, 640, 360, time, 1.0, &ShaderPalette::cyberpunk());
// `texture`: Rgba8Unorm (gpu::TEXTURE_FORMAT), the gpu object's own; sample it in your pipeline.
```

A pipeline takes 40 to 180 ms to compile the first time: `gpu.warm_chain(&chain)` ahead of time, and keep the
old picture until `gpu.is_ready(&chain)`. See `examples/texture.rs`.

## 💡 Related crates

| Crate | What it is |
|---|---|
| [`pixshade-radiance`](https://crates.io/crates/pixshade-radiance) | radiance cascades: 2D light with soft shadows, on the GPU when there is one (`pixshade::radiance`) |
| [`pixshade-math`](https://crates.io/crates/pixshade-math) | the vectors, noise and easing the shaders share (`pixshade::math`), `no_std` |
| `pixshade-cli` | the `pixshade` command: list, render, contact sheets, frames, bench (in the repository) |

More in [`examples/`](https://github.com/FusumaLabs/pixshade/tree/main/crates/pixshade/examples) and on
[docs.rs](https://docs.rs/pixshade). The project lives at [FusumaLabs/pixshade](https://github.com/FusumaLabs/pixshade).

## 📄 License

MIT
