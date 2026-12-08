//! The shader sources. Each file is compiled twice from the same text: here for the CPU and by
//! `tools/kernels` (rust-gpu) for the GPU. Keep to index loops and plain arithmetic: the GPU
//! build cannot lower iterators or `contains`.

pub mod generators;
pub mod post;

use crate::{Info, Kind};

/// Every built-in shader, generators first.
pub const ALL: &[Info] = &[
    Info::generator(
        "plasma",
        "Plasma",
        "Slow colour clouds from the palette",
        generators::plasma,
    ),
    Info::generator(
        "neon_grid",
        "Neon grid",
        "Synthwave sun over a perspective grid",
        generators::neon_grid,
    ),
    Info::generator(
        "tv_snow",
        "TV snow",
        "Noise, new every frame",
        generators::tv_snow,
    ),
    Info::generator(
        "bars",
        "Bars",
        "Palette colours as bars, drifting sideways",
        generators::bars,
    ),
    Info::post(
        "vignette",
        "Vignette",
        "Darkens the corners",
        post::vignette,
    ),
    Info::post(
        "crt",
        "CRT",
        "Scanlines, a slight bulge and a colour fringe",
        post::crt,
    ),
    Info::post("negative", "Negative", "Inverts colours", post::negative),
    Info::post(
        "dither",
        "1-bit dither",
        "Ordered dither between background and foreground",
        post::dither,
    ),
];

#[allow(dead_code)]
const _: Kind = Kind::Generator;
