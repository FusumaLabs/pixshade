//! Post effects: a colour for every `uv` from the picture before it.

use crate::ctx::Ctx;
use crate::frame::Frame;
use crate::math::{Vec2, Vec3, bayer4, smoothstep, vec2, vec3};
#[cfg(target_arch = "spirv")]
use crate::prelude::*;

/// Darkens the corners; `intensity` is how much.
pub fn vignette(f: &Frame, uv: Vec2, c: &Ctx) -> Vec3 {
    let src = f.sample(uv);
    let q = vec2(uv.x - 0.5, uv.y - 0.5);
    let d = q.len() * core::f32::consts::SQRT_2;
    src * (1.0 - c.intensity * smoothstep(0.35, 1.0, d) * 0.85)
}

/// Scanlines, a slight bulge and a colour fringe.
pub fn crt(f: &Frame, uv: Vec2, c: &Ctx) -> Vec3 {
    let q = vec2(uv.x - 0.5, uv.y - 0.5);
    let k = 0.06 * c.intensity * q.dot(q);
    let w = vec2(0.5 + q.x * (1.0 + k * 2.0), 0.5 + q.y * (1.0 + k * 2.0));
    if w.x < 0.0 || w.x > 1.0 || w.y < 0.0 || w.y > 1.0 {
        return Vec3::BLACK;
    }
    let fringe = f.texel_x() * 1.2 * c.intensity;
    let r = f.sample(vec2(w.x + fringe, w.y)).x;
    let g = f.sample(w).y;
    let b = f.sample(vec2(w.x - fringe, w.y)).z;
    let line =
        1.0 - c.intensity * 0.28 * (0.5 + 0.5 * (w.y * c.h as f32 * core::f32::consts::PI).cos());
    vec3(r, g, b) * line
}

/// Inverts colours; `intensity` mixes it in.
pub fn negative(f: &Frame, uv: Vec2, c: &Ctx) -> Vec3 {
    let s = f.sample(uv);
    s.mix(Vec3::WHITE - s, c.intensity)
}

/// Ordered dither between the palette's background and foreground.
pub fn dither(f: &Frame, uv: Vec2, c: &Ctx) -> Vec3 {
    let s = f.sample(uv);
    let x = (uv.x * c.w as f32) as i32;
    let y = (uv.y * c.h as f32) as i32;
    let on = if s.luma() > bayer4(x, y) { 1.0 } else { 0.0 };
    s.mix(c.pal.bg.mix(c.pal.fg, on), c.intensity)
}
