//! The shader sources. Each file is compiled twice from the same text: here for the CPU and by
//! `tools/kernels` (rust-gpu) for the GPU. Keep to index loops and plain arithmetic: the GPU
//! build cannot lower iterators or `contains`.
//!
//! Each file ends up in the catalogue through its `SHADERS` table; `scripts/gen-kernels.nu` reads
//! the same tables to write the GPU entry points.

pub mod blade;
pub mod cyberpunk;
pub mod dmt;
pub mod extra;
pub mod fx;
pub mod ghibli;
pub mod ghibli2;
pub mod ghostty;
pub mod material;
pub mod matrix;
pub mod nature;
pub mod pixel;
pub mod pixel2;
pub mod retro;
pub mod retro2;

use crate::Info;

/// The tables of every file, in catalogue order (families together).
pub const TABLES: [&[Info]; 15] = [
    cyberpunk::SHADERS,
    blade::SHADERS,
    ghibli::SHADERS,
    ghibli2::SHADERS,
    dmt::SHADERS,
    pixel2::SHADERS,
    material::SHADERS,
    matrix::SHADERS,
    retro::SHADERS,
    pixel::SHADERS,
    nature::SHADERS,
    fx::SHADERS,
    extra::SHADERS,
    retro2::SHADERS,
    ghostty::SHADERS,
];
