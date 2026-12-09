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
// @themes:mods
pub mod th_agsl;
pub mod th_bladerunner;
pub mod th_celestial;
pub mod th_cyberpunk;
pub mod th_dune;
pub mod th_expedition;
pub mod th_ghibli;
pub mod th_jedi;
pub mod th_lunar;
pub mod th_matrix;
pub mod th_minecraft;
pub mod th_missions;
pub mod th_missions_sample;
pub mod th_missions_tracks;
pub mod th_moebius;
pub mod th_noir;
pub mod th_retroterminal;
pub mod th_supermario;
pub mod th_synthwave;
pub mod th_turbotransform;
pub mod th_winter;
// @end

use crate::Info;

/// The tables of every file, in catalogue order (families together).
pub const TABLES: [&[Info]; 33] = [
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
    // @themes:tables
    th_winter::SHADERS,
    th_retroterminal::SHADERS,
    th_noir::SHADERS,
    th_matrix::SHADERS,
    th_cyberpunk::SHADERS,
    th_synthwave::SHADERS,
    th_expedition::SHADERS,
    th_lunar::SHADERS,
    th_celestial::SHADERS,
    th_dune::SHADERS,
    th_moebius::SHADERS,
    th_ghibli::SHADERS,
    th_bladerunner::SHADERS,
    th_turbotransform::SHADERS,
    th_missions::SHADERS,
    th_jedi::SHADERS,
    th_supermario::SHADERS,
    th_minecraft::SHADERS,
    // @end
];
