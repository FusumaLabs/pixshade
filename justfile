default:
    @just --list

# Regenerate the entry points and compile the shaders to WGSL with rust-gpu (needs cargo-gpu)
kernels:
    nu scripts/gen-kernels.nu
    cd tools/kernels && cargo gpu build --shader-crate . --output-dir ../../target/kernels --auto-install-rust-toolchain --target spirv-unknown-naga-wgsl
    cp target/kernels/pixshade_kernels.wgsl crates/pixshade/kernels.wgsl

check:
    cargo fmt --all --check
    cargo clippy --workspace --all-targets --release -- -D warnings
    cargo test --release --workspace
