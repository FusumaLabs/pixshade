# Changelog

All notable changes to this project are documented here. It is generated from
[Conventional Commits](https://www.conventionalcommits.org) by
[git-cliff](https://git-cliff.org) — do not edit it by hand.

## [0.3.1](https://github.com/FusumaLabs/pixshade/compare/v0.3.0...v0.3.1) — 2026-12-09

### ✨ Features

- **cli:** The pixshade command line, and agsl2rs as the theme generator ([`c1549f2`](https://github.com/FusumaLabs/pixshade/commit/c1549f2fd42dfcfc01cb6564753690f0210dbba9))
- **shaders:** The legendary themes of the Porsche app, 75 effects translated from AGSL ([`74e5967`](https://github.com/FusumaLabs/pixshade/commit/74e59673304e88c29141446c69fc898ff5e6b20f))

### 🧪 Tests

- **cli:** Integration tests for the pixshade binary ([`b7098dd`](https://github.com/FusumaLabs/pixshade/commit/b7098dd81d2082507dce2b7f85c9416d1a50cb42))

## [0.3.0](https://github.com/FusumaLabs/pixshade/compare/v0.2.1...v0.3.0) — 2026-12-09

### ⚠️ Breaking changes

- The whole catalogue: 200 shaders in nine families, groups, presets, a Renderer, background pipeline warming ([`a1d297e`](https://github.com/FusumaLabs/pixshade/commit/a1d297e951bdd7b33b27895ea9a5358800f040c9))
- Pixshade becomes a family of crates: pixshade-radiance and pixshade-math stand alone ([`2c7188f`](https://github.com/FusumaLabs/pixshade/commit/2c7188fe6c3ab0c07baa45122ef8f02957d29d48))
- **radiance:** Bilinear fix, exact march, probes beyond the edge, ambient light, a Solver that keeps its memory ([`4edb54b`](https://github.com/FusumaLabs/pixshade/commit/4edb54bf720fe1d4544fac5a6a47a2b213bbfc6a))

### ✨ Features

- **radiance:** The solver runs on the GPU when there is one, the CPU when not; one source for both ([`fd03976`](https://github.com/FusumaLabs/pixshade/commit/fd039768cc6f0d663901b3b0ac78f83f436d7148))
- The whole catalogue: 200 shaders in nine families, groups, presets, a Renderer, background pipeline warming ([`a1d297e`](https://github.com/FusumaLabs/pixshade/commit/a1d297e951bdd7b33b27895ea9a5358800f040c9))
- **radiance:** Bilinear fix, exact march, probes beyond the edge, ambient light, a Solver that keeps its memory ([`4edb54b`](https://github.com/FusumaLabs/pixshade/commit/4edb54bf720fe1d4544fac5a6a47a2b213bbfc6a))

### 🐛 Bug fixes

- **radiance:** Name the view of the cascade above (clippy type_complexity) ([`5d79785`](https://github.com/FusumaLabs/pixshade/commit/5d7978561ed55cf57b8ab5d4571f7f4ecdc4421b))

### ♻️ Refactor

- Pixshade becomes a family of crates: pixshade-radiance and pixshade-math stand alone ([`2c7188f`](https://github.com/FusumaLabs/pixshade/commit/2c7188fe6c3ab0c07baa45122ef8f02957d29d48))

### 🔧 Chores

- The release preview names the three crates; fuzz lockfile ([`e3a3b91`](https://github.com/FusumaLabs/pixshade/commit/e3a3b91a869dafcbd8b686625d75d72e7062e800))

## [0.2.1](https://github.com/FusumaLabs/pixshade/compare/v0.2.0...v0.2.1) — 2026-12-09

### ✨ Features

- **radiance:** Solve_on(threads), a cost table and a benchmark example ([`0e20a51`](https://github.com/FusumaLabs/pixshade/commit/0e20a51c6c1edf0034dcd1ec1da1822670e0b0d2))

## [0.2.0](https://github.com/FusumaLabs/pixshade/compare/v0.1.2...v0.2.0) — 2026-12-09

### ✨ Features

- **radiance:** Radiance cascades, 2D light with soft shadows (CPU, one core where there are no threads) ([`4715df8`](https://github.com/FusumaLabs/pixshade/commit/4715df818f852d8a83e67a3b822a3a490542113c))

### 📚 Documentation

- Fix the radiance doc links ([`1a09b97`](https://github.com/FusumaLabs/pixshade/commit/1a09b97841debdf7fff84326998be07781db34ef))

## [0.1.2](https://github.com/FusumaLabs/pixshade/compare/v0.1.1...v0.1.2) — 2026-12-09

### ✨ Features

- Info::generate, one generator pixel for hosts that draw pixel by pixel ([`21147a3`](https://github.com/FusumaLabs/pixshade/commit/21147a30a13fc92af2c7a2aa21191eb6515a5881))

## [0.1.1](https://github.com/FusumaLabs/pixshade/compare/v0.1.0...v0.1.1) — 2026-12-09

### 🔄 CI and release

- Bump softprops/action-gh-release from 2 to 3 (#1) ([`7356c7b`](https://github.com/FusumaLabs/pixshade/commit/7356c7b8da0d5b3194d596c4a601c325209070da))

### 🔧 Chores

- Do not track the kernels build output ([`21ba88b`](https://github.com/FusumaLabs/pixshade/commit/21ba88b5e1275d1b2c7fed353dbf42cb6dbaed25))
- Bring the project up to the house standard (crate at the root, edition 2024, lints, CI on four hosts, fuzz, nu tooling) ([`ad362ab`](https://github.com/FusumaLabs/pixshade/commit/ad362abc53cbd4ef673df6a91e13862755940038))

## [0.1.0](https://github.com/FusumaLabs/pixshade/releases/tag/v0.1.0) — 2026-12-09

### ✨ Features

- Pixshade, shaders written once in Rust for CPU and GPU (rust-gpu to WGSL) ([`e8ecf59`](https://github.com/FusumaLabs/pixshade/commit/e8ecf59645a4e28e19a08d9049dc9ce75d5b7337))

### 🔧 Chores

- Repository metadata ([`824c878`](https://github.com/FusumaLabs/pixshade/commit/824c878fe66630f493c4eb4e38a2ffc895f9f983))


