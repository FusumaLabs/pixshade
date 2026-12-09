<div align="center">

# 🎨 pixshade

**Per-pixel shaders, written once in Rust.**<br>
CPU as plain code, GPU as WGSL, microcontrollers with no allocator.

[![crates.io](https://img.shields.io/crates/v/pixshade.svg)](https://crates.io/crates/pixshade)
[![docs.rs](https://img.shields.io/docsrs/pixshade)](https://docs.rs/pixshade)
[![CI](https://github.com/FusumaLabs/pixshade/actions/workflows/ci.yml/badge.svg)](https://github.com/FusumaLabs/pixshade/actions/workflows/ci.yml)
[![Security](https://github.com/FusumaLabs/pixshade/actions/workflows/security.yml/badge.svg)](https://github.com/FusumaLabs/pixshade/actions/workflows/security.yml)
![license](https://img.shields.io/badge/license-MIT-green)

<img src="docs/sheet.png" alt="Twelve pixshade shaders rendered on the CPU" width="100%">

<sub>Twelve of the 267 shaders, rendered on the CPU by `pixshade sheet`.</sub>

</div>

---

## Crates

| Crate | What it is |
|---|---|
| [`pixshade`](crates/pixshade) | the shader catalogue, chains, CPU and GPU renderers; re-exports the two below |
| [`pixshade-radiance`](crates/pixshade-radiance) | radiance cascades: 2D light with soft shadows, on the GPU when there is one |
| [`pixshade-math`](crates/pixshade-math) | the vectors, noise and easing the shaders share, `no_std` |
| [`pixshade-cli`](crates/pixshade-cli) | the `pixshade` command: list, render, contact sheets, frames, bench (not published) |

The library's own README, with the quick start, the catalogue and the `no_std` guide, is
[`crates/pixshade/README.md`](crates/pixshade/README.md). The API is on [docs.rs](https://docs.rs/pixshade).

```sh
cargo add pixshade                    # CPU
cargo add pixshade --features gpu     # plus the wgpu runner
```

## The command line

```sh
cargo run --release -p pixshade-cli -- list --family cyber
cargo run --release -p pixshade-cli -- render "neon_grid|crt|vignette" -o out.png
cargo run --release -p pixshade-cli -- frames "plasma|vignette" -o frames -n 60
cargo run --release -p pixshade-cli -- bench "plasma" "neon_grid|crt" --runs 10
cargo run --release -p pixshade-cli -- radiance -o light.png
```

`PIXSHADE_GPU=0` forces the CPU; `--cpu` does the same for one command.

## Layout

```text
crates/pixshade/            the shader crate: src/shaders/*.rs, kernels.wgsl (generated), examples, tests
crates/pixshade-radiance/   the light solver, with its own kernels.wgsl
crates/pixshade-math/       shared math
crates/pixshade-cli/        the command line
tools/kernels/              the rust-gpu crate that turns the shaders into WGSL (own workspace)
fuzz/                       cargo-fuzz targets, one per parser
scripts/                    Nushell only: gate, bump, generators, CI helpers, each with tests
```

Theme shaders (`th_*.rs`) are generated from AGSL by [agsl2rs](https://github.com/FusumaLabs/agsl2rs)
and are never edited by hand: `just themes`, then `just kernels`.

## Development

```sh
just --list            # every recipe
just check-all         # fmt, clippy, no_std builds, tests, docs, versions, unused deps, nu tests (~4 min)
just kernels           # after changing a shader: rebuild kernels.wgsl (cargo install cargo-gpu)
just enums             # after adding or removing a shader: regenerate Generator and Effect
just example basic     # run an example
just fuzz-all          # every fuzz target (nightly)
just release 0.5.0     # bump, changelog, tag, push: the Release workflow publishes
```

All crates share one version (`[workspace.package]`) and are released together; dependencies are declared once in
`[workspace.dependencies]`. CI runs on GitHub and Gitea (a nu test keeps them in sync): the gate, Windows, MSRV and
nightlies for lockfile updates, audit and deny, and fuzzing. Commits follow
[Conventional Commits](https://www.conventionalcommits.org); `CHANGELOG.md` comes from
[git-cliff](https://git-cliff.org), so don't edit it by hand.

## License

MIT
