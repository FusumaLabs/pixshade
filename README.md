# pixshade

[![CI](https://github.com/FusumaLabs/pixshade/actions/workflows/ci.yml/badge.svg)](https://github.com/FusumaLabs/pixshade/actions/workflows/ci.yml)
[![Security](https://github.com/FusumaLabs/pixshade/actions/workflows/security.yml/badge.svg)](https://github.com/FusumaLabs/pixshade/actions/workflows/security.yml)
[![Fuzz](https://github.com/FusumaLabs/pixshade/actions/workflows/fuzz.yml/badge.svg)](https://github.com/FusumaLabs/pixshade/actions/workflows/fuzz.yml)
[![crates.io](https://img.shields.io/crates/v/pixshade.svg)](https://crates.io/crates/pixshade)
[![docs.rs](https://img.shields.io/docsrs/pixshade)](https://docs.rs/pixshade)

Per-pixel shaders written once in Rust. The CPU runs them as ordinary code; rust-gpu compiles the
same files to WGSL for the GPU. No UI toolkit, no design system: pass a five-colour palette, a size
and a time, get BGRA pixels. A **chain** is one generator and then post effects, like `neon_grid|crt`.

About 275 shaders in ten families (cyberpunk, Material 3, Matrix, retro terminals, pixel art,
nature, Ghostty, Ghibli, hyperspace, legendary themes): 148 generators and 127 post effects. `catalog()` lists them,
`groups` sorts them for a gallery, `presets` are ready-made chains with a palette, and `Renderer`
runs a chain on the GPU when there is one and on the CPU when there is not.

**A family of crates**, one per technique, each usable alone:

| crate | what it is |
|---|---|
| [`pixshade`](https://crates.io/crates/pixshade) | the shader chain (this crate); re-exports the others |
| [`pixshade-radiance`](crates/pixshade-radiance) | radiance cascades: 2D light with soft shadows, on the GPU when there is one (`pixshade::radiance`) |
| [`pixshade-cli`](crates/pixshade-cli) | the `pixshade` command: list, render, contact sheets, frames, bench, light a scene, translate AGSL (not published yet) |
| [`pixshade-math`](crates/pixshade-math) | the vectors, noise and easing they share (`pixshade::math`) |

**Legendary themes** are the shader backgrounds and foregrounds of the Porsche app's legendary themes (Cyberpunk,
Blade Runner, Matrix, Moebius, Ghibli, Jedi, Dune, Synthwave, Mission S, Turbo Transform, Winter, Noir, Expedition 33,
Lunar New Year, Celestial, Super Mario, Minecraft, Retro Terminal), translated from AGSL to Rust: a background is a
generator (`moebius_desert`, `ghibli_valley`, `blade_city`, `jedi_battle`), a foreground a post effect
(`winter_snow_front`, `matrix_rain_front`, `retro_crt_green`). They keep the theme's own colours and ignore the palette.
What the app computes from the interface or the clock is fixed: a day of two minutes drives the hour and daylight,
the weather is clear (rain and snow are variants), tiles are six cards. Title and screen effects act on the whole
picture, as they do on text in the app. See `th_*.rs` in `src/shaders`; they are generated, see below.

A few to start with. Generators: `plasma`, `neon_grid`, `digital_rain`, `starfield`, `gh_meadow`,
`platformer`, `bars`. Post effects: `crt`, `vhs`, `bloom`, `gameboy`, `vignette`, `dither`.
`cargo run --example list` prints all of them.

## Typed

Shaders are enums, so a chain needs no strings and a wrong name does not compile:

```rust
use pixshade::{Effect, Generator};

let chain = Generator::NeonGrid.then(Effect::Crt).then(Effect::Vignette);
```

`Generator` (background generators) and `Effect` (post effects) list the whole catalogue; each has `ALL`, `id()`,
`info()`, `name()`, `family()` and `of(family)`. `just enums` regenerates them after the catalogue changes (a test fails
while they are stale). Strings still work: `Chain::parse("neon_grid|crt")`.

## `no_std`: shaders on a microcontroller

The shader functions need no allocator. Turn the default `std` feature off and ask for `libm` and the crate builds for a
bare-metal chip (the gate builds it for `thumbv7em-none-eabihf`):

```toml
pixshade = { version = "0.3", default-features = false, features = ["libm"] }
```

Take only the looks you draw, one feature per family (`cyberpunk`, `material3`, `matrix`, `retro`, `pixel`, `nature`,
`ghostty`, `ghibli`, `dmt`; `families` is all of them and on by default):

```toml
pixshade = { version = "0.3", default-features = false, features = ["libm", "retro", "matrix"] }
```

A family left out takes its shaders, its `Generator` and `Effect` variants and its catalogue entries with it.

You keep the shaders, `Generator`, `Effect`, `Info`, `by_id` and `all()`, and draw pixel by pixel:
`Generator::NeonGrid.info().generate(uv, &ctx)` (`Info::apply` for a post effect over a `Frame` you hold). Chains, the
list `catalog()`, presets, groups, the CPU and GPU renderers and the light solver are the `std` layer.

## The legendary themes are generated

`src/shaders/th_*.rs` and `th_groups.rs` come from [agsl2rs](https://github.com/FusumaLabs/agsl2rs), a Rust translator
from AGSL (typed, with overloads, `out` parameters and swizzles), plus its `themes.toml` spec of what each theme's Kotlin
feeds its shaders. Do not edit them by hand: `just themes` regenerates them (needs a checkout of agsl2rs and the app's
AGSL), then `just kernels`. Textures the app bakes once (the Death Star, the planet, the explosions, the Night City
skyline) are computed where they are read, so the CPU and the GPU need no bake step.

## The command line

`cargo install --path crates/pixshade-cli` gives `pixshade`: `list`, `render`, `sheet`, `frames`, `bench`, `radiance`,
`gpu`, `agsl` (see [its README](crates/pixshade-cli/README.md)).

## Install

```sh
cargo add pixshade                    # CPU
cargo add pixshade --features gpu     # plus the wgpu runner (`pixshade::gpu::Gpu`, and `Renderer` uses it)
```

## Use

```rust
use pixshade::{Chain, ShaderPalette, cpu};

let chain = Chain::parse("neon_grid|crt|vignette")?;
let bgra = cpu::render(&chain, 1280, 720, 1.5, 1.0, &ShaderPalette::cyberpunk());
assert_eq!(bgra.len(), 1280 * 720 * 4);
# Ok::<(), pixshade::ChainError>(())
```

GPU first, CPU when there is none (with the feature `gpu`; without it this is the CPU):

```rust
use pixshade::{Chain, Family, Renderer};

let mut renderer = Renderer::new();
let chain = Chain::parse("gh_meadow|film_grain")?;
let bgra = renderer.render(&chain, 320, 180, 0.0, 1.0, &Family::Ghibli.palette());
assert_eq!(bgra.len(), 320 * 180 * 4);
# Ok::<(), pixshade::ChainError>(())
```

On the GPU a shader's pipeline takes 40 to 180 ms to compile the first time it is used:
`Gpu::warm_chain` compiles in the background and `Gpu::is_ready` says when, so a UI keeps its old
picture instead of stalling a frame. `PIXSHADE_GPU=0` pretends there is no GPU.

More in [`examples/`](examples) (`just examples`, `just example basic`) and on
[docs.rs](https://docs.rs/pixshade).

## Development

```sh
just              # list tasks
just check-all    # the quality gate: fmt, clippy, tests, versions, nu tests
just kernels      # after changing a shader: regenerate kernels.wgsl (cargo install cargo-gpu)
just fuzz-all     # every cargo-fuzz target (nightly)
just audit deny   # supply chain
just update-deps  # cargo update (+ fuzz/) → gate → commit → push
just release 0.2.0       # bump, changelog, tag, push → Release workflow
just release-all 0.2.0   # … to GitHub and Gitea
```

Layout:

```text
crates/           the technique crates (pixshade-radiance) and what they share (pixshade-math);
                  all crates have one version and are released together
src/lib.rs        chains and the catalogue; cpu.rs and gpu.rs run them
src/shaders/      the shader sources, a file per look: compiled here for the CPU, by tools/kernels
                  for the GPU. A shader is a function and a row in its file's `SHADERS` table
src/groups.rs     which gallery group each shader is in; presets.rs the ready-made chains
kernels.wgsl      generated by `just kernels` (rust-gpu), committed (4 MB: one entry point a shader)
tools/kernels/    the rust-gpu crate (own workspace; needs cargo-gpu)
tests/            the public API as a user sees it
examples/         runnable examples (just example <name>)
fuzz/             cargo-fuzz targets (nightly), one per parser/decoder
scripts/          all tooling, Nushell only (justfile recipes run in nu too):
                  version, bump, release, remotes, CI helpers, quality gate —
                  each with tests in scripts/tests/
```

CI runs on GitHub **and** Gitea (a nu test keeps the two in sync): quality gate,
tests on macOS and Windows, MSRV, and three nightlies — lockfile
update + gate + push (GitHub 02:00, Gitea 02:30 UTC), `cargo audit` + `cargo deny`
(03:00), fuzzing every target (04:00). Dependabot keeps the GitHub actions current.
Commits follow [Conventional Commits](https://www.conventionalcommits.org);
`CHANGELOG.md` is generated by [git-cliff](https://git-cliff.org) — don't edit it by hand.

## License

MIT
