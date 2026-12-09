#!/usr/bin/env nu
# Regenerates the GPU entry points and compiles the shaders to WGSL (rust-gpu via cargo-gpu).
# Needs `cargo install cargo-gpu`; the first run installs rust-gpu's own nightly toolchain.

def main [] {
    let root = ($env.FILE_PWD | path dirname)
    ^nu ($root | path join scripts gen-kernels.nu)
    cd ($root | path join tools kernels)
    ^cargo gpu build --shader-crate . --output-dir ../../target/kernels --auto-install-rust-toolchain --target spirv-unknown-naga-wgsl
    cp ($root | path join target kernels pixshade_kernels.wgsl) ($root | path join kernels.wgsl)
}
