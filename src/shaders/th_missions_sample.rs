//! Mission S, the part the app computes once per frame in Kotlin (`MissionSTracks.sample`): the timeline of the lines
//! (flowing, uniting into one line, the camera rising to the plan of a circuit and dropping back), the circuit seen from
//! the camera, and the laser that draws it. Ported line by line; the circuits are in `th_missions_tracks`.

use super::th_missions_tracks::{POINTS, TRACKS};
use crate::math::glsl::{Vec4, *};
use crate::math::{Vec2, vec2};

/// Seconds a circuit stays.
pub const CYCLE: f32 = 26.0;
const REVEAL_FROM: f32 = 11.8;
const REVEAL_TO: f32 = 14.2;
const REVEAL_OVERSHOOT: f32 = 1.06;
const CHAOS: f32 = 0.8;
const SEED_STEP: f32 = 1.37;
const UNITED_SQUEEZE: f32 = 0.4;
const PERSPECTIVE: f32 = 0.22;
const BASE_GAP: f32 = 0.0125;

/// The values the shader takes: the circuit, its extent, the timeline and the laser.
pub struct Mission {
    /// The circuit as the camera sees it, the first point repeated at the end.
    pub pts: [Vec2; 97],
    /// Its extent.
    pub ext: Vec2,
    /// Unite, loop mix, chaos, gap.
    pub st: Vec4,
    /// Height seeds, morph, light visibility.
    pub sd: Vec4,
    /// The laser: head along the circuit, how ghostly it is, whether it runs.
    pub rv: Vec4,
}

fn smooth(x: f32) -> f32 {
    let t = x.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn ramp(t: f32, from: f32, to: f32) -> f32 {
    smooth((t - from) / (to - from))
}

fn hill(x: f32, time: f32, seed: f32) -> f32 {
    let s = seed * SEED_STEP;
    0.34 * sin(1.7 * x + s - time * 0.25)
        + 0.20 * sin(3.1 * x + s * 2.0 - time * 0.5)
        + 0.10 * sin(5.2 * x - time * 0.8 + s)
}

/// The state of Mission S at `time` seconds.
pub fn sample(time: f32) -> Mission {
    let cycle = floor(time / CYCLE);
    let t = time - cycle * CYCLE;
    let from = floor(cycle % 20.0);
    let unite = ramp(t, 7.6, 9.8) * (1.0 - ramp(t, 16.6, 18.2));
    let loop_mix = ramp(t, 9.6, 10.2) * (1.0 - ramp(t, 16.2, 16.7));
    let up = ramp(t, 9.8, 11.8) * (1.0 - ramp(t, 15.4, 16.4));
    let pitch = up * core::f32::consts::FRAC_PI_2;
    let (sin_p, cos_p) = (sin(pitch), cos(pitch));
    let mut pts = [Vec2 { x: 0.0, y: 0.0 }; 97];
    let (mut ex, mut ey) = (0.0f32, 0.0f32);
    let track = from as usize;
    let mut i = 0;
    while i < POINTS {
        let x = TRACKS[track][i * 2];
        let z = TRACKS[track][i * 2 + 1];
        let h = hill(x, time, from);
        let xr = x * cos_p - z * sin_p;
        let zr = x * sin_p + z * cos_p;
        let sy = zr * sin_p + h * cos_p;
        let depth = zr * cos_p - h * sin_p;
        let persp = 1.0 / (1.0 + PERSPECTIVE * sin_p * depth);
        pts[i] = vec2(xr * persp, sy * persp);
        ex = max(ex, abs(pts[i].x));
        ey = max(ey, abs(pts[i].y));
        i += 1;
    }
    pts[POINTS] = pts[0];
    let lin = ((t - REVEAL_FROM) / (REVEAL_TO - REVEAL_FROM)).clamp(0.0, 1.0);
    let chaos = CHAOS * (1.0 - ramp(t, 0.0, 3.5) + ramp(t, 16.6, 17.4)).clamp(0.0, 1.0);
    Mission {
        pts,
        ext: vec2(ex, ey),
        st: Vec4 {
            x: unite,
            y: loop_mix,
            z: chaos,
            w: BASE_GAP * (1.0 - UNITED_SQUEEZE * unite),
        },
        sd: Vec4 {
            x: from * SEED_STEP,
            y: from * SEED_STEP,
            z: 0.0,
            w: ramp(t, 10.4, 11.2) * (1.0 - ramp(t, 15.4, 16.0)),
        },
        rv: Vec4 {
            x: lin * REVEAL_OVERSHOOT,
            y: 1.0 - ramp(t, REVEAL_TO + 0.2, REVEAL_TO + 1.2),
            z: ramp(t, REVEAL_FROM - 0.1, REVEAL_FROM + 0.1)
                * (1.0 - ramp(t, REVEAL_TO + 0.1, REVEAL_TO + 1.6)),
            w: 0.0,
        },
    }
}
