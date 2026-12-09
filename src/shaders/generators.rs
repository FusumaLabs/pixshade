//! Generators: a colour for every `uv` (0..1, y down) from nothing.

use crate::ctx::Ctx;
use crate::math::{Vec2, Vec3, fbm, fract, glow, hash2, hash3, sat, smoothstep, step, vec2};
#[cfg(target_arch = "spirv")]
use crate::prelude::*;

/// Slow colour clouds from the palette.
pub fn plasma(uv: Vec2, c: &Ctx) -> Vec3 {
    let p = vec2(uv.x * c.aspect(), uv.y) * 3.0;
    let t = c.time * 0.25;
    let n = fbm(p + vec2(t, -t * 0.7), 4);
    let m = fbm(p * 1.7 + vec2(-t * 0.5, t) + vec2(n * 2.0, n * 2.0), 3);
    let base = c.pal.bg.mix(c.pal.a, smoothstep(0.25, 0.75, n));
    let tint = base.mix(c.pal.b, smoothstep(0.4, 0.8, m) * 0.7);
    tint.mix(c.pal.c, smoothstep(0.7, 0.95, n * m * 1.6) * 0.6)
}

/// Synthwave: striped sun, horizon haze and a scrolling perspective grid.
pub fn neon_grid(uv: Vec2, c: &Ctx) -> Vec3 {
    let p = &c.pal;
    let horizon = 0.56;
    let mut col;
    if uv.y < horizon {
        let t = uv.y / horizon;
        col = p.bg.mix(p.c * 0.35, t * t);
        let g = vec2(uv.x * 160.0 * c.aspect(), uv.y * 90.0).floor();
        let h = hash2(g.x as i32, g.y as i32);
        if h > 0.992 && t < 0.7 {
            col = col + p.fg * ((c.time * 2.0 + h * 40.0).sin() * 0.3 + 0.5) * (1.0 - t);
        }
        let q = vec2((uv.x - 0.5) * c.aspect(), uv.y - 0.34);
        let d = q.len();
        let slit = {
            let y = (q.y + 0.18) / 0.36;
            let f = fract(y * 9.0 - c.time * 0.2);
            step(0.12 + 0.35 * (1.0 - sat(y)), f)
        };
        let sun = smoothstep(0.205, 0.195, d) * if q.y > -0.02 { slit } else { 1.0 };
        let sun_col = p.a.mix(p.c, sat((q.y + 0.2) / 0.4));
        col = col.mix(sun_col, sun);
        col = col + p.c * glow(d - 0.2, 7.0) * 0.18;
    } else {
        let y = uv.y - horizon;
        let depth = 0.06 / y.max(0.002);
        let x = (uv.x - 0.5) * c.aspect() * depth;
        let z = depth * 2.0 + c.time * 1.5;
        let lx = (fract(x) - 0.5).abs();
        let lz = (fract(z) - 0.5).abs();
        let w = 0.03 + 0.012 * depth;
        let line = sat(smoothstep(0.5 - w, 0.5, lx) + smoothstep(0.5 - w, 0.5, lz));
        let fade = sat(1.0 - depth * 0.07);
        col = p.bg.mix(p.b * 0.12, sat(y * 3.0));
        col = col + p.b * line * fade * 1.4 + p.c * line * fade * 0.25;
    }
    col + p.c * glow((uv.y - horizon) * 6.0, 14.0) * 0.45
}

/// Noise, new every frame (30 a second).
pub fn tv_snow(uv: Vec2, c: &Ctx) -> Vec3 {
    let frame = (c.time * 30.0) as i32;
    let x = (uv.x * c.w as f32) as i32;
    let y = (uv.y * c.h as f32) as i32;
    let n = hash3(x, y, frame);
    c.pal.bg.mix(c.pal.fg, n)
}

/// The three brand colours and the foreground as vertical bars that drift sideways.
pub fn bars(uv: Vec2, c: &Ctx) -> Vec3 {
    let x = fract(uv.x + c.time * 0.1) * 4.0;
    let p = &c.pal;
    if x < 1.0 {
        p.a
    } else if x < 2.0 {
        p.b
    } else if x < 3.0 {
        p.c
    } else {
        p.fg
    }
}
