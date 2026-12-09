//! What one value of a cascade is: the rays of a probe, marched and joined to the cascade above.
//!
//! This file is compiled twice: as part of this crate, where it runs on the CPU over slices, and
//! by rust-gpu (`tools/radiance-kernels`), where it runs in a compute shader over storage
//! buffers. So it is written in the Rust rust-gpu takes: loops by index, no iterators, no
//! `Option`, no numbers that are not finite. [`World`] is all it knows of where the scene is kept.

use crate::math::{Vec3, vec3};
#[cfg(target_arch = "spirv")]
use crate::prelude::*;

/// Below this transmittance a ray is treated as fully blocked.
pub const BLOCKED: f32 = 1e-4;
/// The chamfer distance (steps of 1 and √2) overestimates the true distance by up to 8.24 %.
pub const CHAMFER_SAFE: f32 = 0.92;
/// Half the diagonal of a pixel twice over: from a point to its cell centre, and from a
/// matter cell's centre to its edge.
pub const CELL_SLACK: f32 = 1.5;
/// A jump through empty space shorter than this is not worth leaving the cell walk for.
pub const MIN_JUMP: f32 = 1.0;
/// Further than any ray goes: stands for "never" where a distance is asked for.
pub const NEVER: f32 = 1e30;
/// A full turn.
pub const TURN: f32 = 6.283_185_5;

const DARK: Vec3 = vec3(0.0, 0.0, 0.0);

/// The scene and the cascade above, wherever they are kept.
pub trait World {
    /// Width of the scene in cells.
    fn width(&self) -> u32;
    /// Height of the scene in cells.
    fn height(&self) -> u32;
    /// Distance from cell `i` to the nearest cell that absorbs.
    fn field(&self, i: usize) -> f32;
    /// Absorption of cell `i` per pixel of path.
    fn absorption(&self, i: usize) -> f32;
    /// The colour cell `i` glows with.
    fn source(&self, i: usize) -> Vec3;
    /// The direction of ray `k` of the cascade being traced.
    fn dir(&self, k: usize) -> (f32, f32);
    /// Stored value `i` of the cascade above.
    fn above(&self, i: usize) -> Vec3;
}

/// Ray `k` of `dirs`: `θ = 2π (k + ½) / dirs`.
pub fn direction(k: usize, dirs: u32) -> (f32, f32) {
    let angle = TURN * (k as f32 + 0.5) / dirs as f32;
    (angle.cos(), angle.sin())
}

/// The point `t` along `dir` from `p`.
pub fn along(p: (f32, f32), dir: (f32, f32), t: f32) -> (f32, f32) {
    (p.0 + dir.0 * t, p.1 + dir.1 * t)
}

/// The layout of one cascade.
#[derive(Clone, Copy)]
#[cfg_attr(not(target_arch = "spirv"), derive(Debug, PartialEq))]
pub struct Level {
    /// Pixels between two probes.
    pub spacing: f32,
    /// Probes before the scene's first pixel, per axis: 1 where the grid is coarser than the
    /// pixels, so that the edge pixels too lie between four probes.
    pub pad: f32,
    /// Probes per row.
    pub cols: u32,
    /// Rows of probes.
    pub rows: u32,
    /// Rays per probe.
    pub dirs: u32,
    /// Rays averaged into one stored value: the four that share a ray of the cascade below, or
    /// all of them in cascade 0.
    pub group: u32,
    /// Where its rays start, in pixels from the probe.
    pub start: f32,
    /// Where they end.
    pub end: f32,
}

/// Four probes around a point and how much each counts.
#[derive(Clone, Copy)]
#[cfg_attr(not(target_arch = "spirv"), derive(Debug))]
pub struct Around {
    /// The probes.
    pub at: [usize; 4],
    /// Their bilinear weights; they add up to 1.
    pub weight: [f32; 4],
}

/// One axis of [`Level::around`]: the two probes either side of `v` and how far `v` is towards
/// the second.
fn axis(v: f32, spacing: f32, pad: f32, n: u32) -> (u32, u32, f32) {
    let last = (n - 1) as f32;
    let g = (v / spacing - 0.5 + pad).max(0.0).min(last);
    let i0 = g.floor() as u32;
    let i1 = if i0 + 1 < n { i0 + 1 } else { n - 1 };
    (i0, i1, g - i0 as f32)
}

impl Level {
    /// How many probes it has.
    pub fn probes(&self) -> usize {
        self.cols as usize * self.rows as usize
    }

    /// Stored values per probe.
    pub fn stored(&self) -> usize {
        (self.dirs / self.group) as usize
    }

    /// Stored values in all.
    pub fn len(&self) -> usize {
        self.probes() * self.stored()
    }

    /// Where probe `probe` sits.
    pub fn probe_centre(&self, probe: usize) -> (f32, f32) {
        let x = probe % self.cols as usize;
        let y = probe / self.cols as usize;
        (
            (x as f32 + 0.5 - self.pad) * self.spacing,
            (y as f32 + 0.5 - self.pad) * self.spacing,
        )
    }

    /// The four probes around `pos` with their bilinear weights.
    pub fn around(&self, pos: (f32, f32)) -> Around {
        let (x0, x1, fx) = axis(pos.0, self.spacing, self.pad, self.cols);
        let (y0, y1, fy) = axis(pos.1, self.spacing, self.pad, self.rows);
        let cols = self.cols as usize;
        Around {
            at: [
                y0 as usize * cols + x0 as usize,
                y0 as usize * cols + x1 as usize,
                y1 as usize * cols + x0 as usize,
                y1 as usize * cols + x1 as usize,
            ],
            weight: [
                (1.0 - fx) * (1.0 - fy),
                fx * (1.0 - fy),
                (1.0 - fx) * fy,
                fx * fy,
            ],
        }
    }
}

/// Traces one cascade and joins it to the one above.
pub struct Tracer<'a, W: World> {
    /// The scene, the directions and what the cascade above stored.
    pub world: &'a W,
    /// The cascade being traced.
    pub level: Level,
    /// The cascade above; read only when `has_up`.
    pub up: Level,
    /// False for the top cascade.
    pub has_up: bool,
    /// The paper's bilinear fix (`Merge::Bilinear`) instead of plain merging.
    pub bilinear: bool,
    /// Light from beyond the scene's edge.
    pub ambient: Vec3,
}

impl<W: World> Tracer<'_, W> {
    /// What every ray of one probe shares: where it sits, whether its rays cross only empty
    /// space, and the four probes above it.
    fn probe(&self, probe: usize) -> ((f32, f32), bool, Around) {
        let level = self.level;
        let origin = level.probe_centre(probe);
        let mut around = Around {
            at: [0; 4],
            weight: [0.0; 4],
        };
        // How far the rays of this probe get from it: when nothing absorbs within that, they
        // are not traced at all. In a scene that is mostly empty this is most rays of the lower
        // cascades.
        let mut reach = level.end;
        if self.has_up {
            around = self.up.around(origin);
            if self.bilinear {
                // the paths bend towards probes up to √2 spacings away
                reach = level.end + self.up.spacing * 1.5;
            }
        }
        (origin, self.empty_around(origin) >= reach, around)
    }

    /// Stored value `n` of the cascade: the mean of one group of rays of one probe, each already
    /// joined to the light beyond it (pre-averaging: the cascade below reads one value where it
    /// would read four).
    pub fn stored(&self, n: usize) -> Vec3 {
        let level = self.level;
        let per = level.stored();
        let (origin, open, around) = self.probe(n / per);
        let group = level.group as usize;
        let mut sum = DARK;
        let mut k = (n % per) * group;
        let stop = k + group;
        while k < stop {
            sum = sum + self.ray(origin, k, open, &around);
            k += 1;
        }
        sum / group as f32
    }

    /// Ray `n % dirs` of probe `n / dirs`, joined to the light beyond it: what a GPU invocation
    /// computes (one ray each, the cascade below averages four of them when it reads).
    #[allow(
        dead_code,
        reason = "the GPU kernel calls it; the CPU solver pre-averages with `stored`"
    )]
    pub fn single(&self, n: usize) -> Vec3 {
        let dirs = self.level.dirs as usize;
        let (origin, open, around) = self.probe(n / dirs);
        self.ray(origin, n % dirs, open, &around)
    }

    /// A radius around `p` in which nothing absorbs (0 when unknown).
    pub fn empty_around(&self, p: (f32, f32)) -> f32 {
        let w = self.world.width();
        let h = self.world.height();
        if p.0 >= 0.0 && p.1 >= 0.0 && p.0 < w as f32 && p.1 < h as f32 {
            let i = p.1 as u32 as usize * w as usize + p.0 as u32 as usize;
            self.world.field(i) * CHAMFER_SAFE - CELL_SLACK
        } else {
            0.0
        }
    }

    /// The gathered light and what gets through on the ray's own interval.
    fn straight(&self, from: (f32, f32), dir: (f32, f32), open: bool) -> (Vec3, f32) {
        if open {
            (DARK, 1.0)
        } else {
            march_along(self.world, from, dir, self.level.end - self.level.start)
        }
    }

    /// The light along ray `k` of the probe at `origin`, to the edge of the scene. `open`: the
    /// ray crosses only empty space on its own interval. `around`: the four probes of the
    /// cascade above around `origin`.
    fn ray(&self, origin: (f32, f32), k: usize, open: bool, around: &Around) -> Vec3 {
        let level = self.level;
        let dir = self.world.dir(k);
        let from = along(origin, dir, level.start);
        if !self.has_up {
            let (near, through) = self.straight(from, dir, open);
            return near + self.ambient * through;
        }
        let per = self.up.stored();
        if !self.bilinear {
            let (near, through) = self.straight(from, dir, open);
            if through <= 0.0 {
                return near;
            }
            let at = |j: usize| self.world.above(around.at[j] * per + k) * around.weight[j];
            // written out: rust-gpu (naga) gets a loop over an array's elements wrong
            let far = at(0) + at(1) + at(2) + at(3);
            return near + far * through;
        }
        self.leg(from, dir, (k, per), open, around, 0)
            + self.leg(from, dir, (k, per), open, around, 1)
            + self.leg(from, dir, (k, per), open, around, 2)
            + self.leg(from, dir, (k, per), open, around, 3)
    }

    /// One of the four marches of the bilinear fix: the ray traced to where the matching rays of
    /// probe `j` above start, joined to that probe's light, weighted.
    fn leg(
        &self,
        from: (f32, f32),
        dir: (f32, f32),
        (k, per): (usize, usize),
        open: bool,
        around: &Around,
        j: usize,
    ) -> Vec3 {
        let wt = around.weight[j];
        if wt <= 0.0 {
            return DARK;
        }
        let q = around.at[j];
        let beyond = self.world.above(q * per + k);
        if open {
            return beyond * wt;
        }
        // to where rays 4k … 4k+3 of probe q start
        let to = along(self.up.probe_centre(q), dir, self.level.end);
        let (near, through) = march(self.world, from, to);
        (near + beyond * through) * wt
    }
}

/// The light at pixel `n` of a `width` wide scene from cascade 0 where it is coarser than the
/// pixels: the bilinear mix of the four probes around the pixel's centre. `world.above` is what
/// cascade 0 stored.
pub fn between<W: World>(world: &W, level: &Level, n: usize) -> Vec3 {
    let w = world.width() as usize;
    let around = level.around(((n % w) as f32 + 0.5, (n / w) as f32 + 0.5));
    world.above(around.at[0]) * around.weight[0]
        + world.above(around.at[1]) * around.weight[1]
        + world.above(around.at[2]) * around.weight[2]
        + world.above(around.at[3]) * around.weight[3]
}

/// One axis of [`clip`]: narrows `[t.0, t.1]` to where the ray is inside `[0, size)`. False when
/// it never is.
fn clip_axis(p: f32, v: f32, inv: f32, size: f32, t: &mut (f32, f32)) -> bool {
    if v == 0.0 {
        return p >= 0.0 && p < size;
    }
    let near = -p * inv;
    let far = (size - p) * inv;
    t.0 = t.0.max(near.min(far));
    t.1 = t.1.min(near.max(far));
    true
}

/// The part of the ray `a + d·t`, `t` in `[0, len]`, that lies inside a `w × h` rectangle:
/// whether there is one, where it starts and where it ends. `inv` is `1 / d` per axis.
pub fn clip(
    a: (f32, f32),
    d: (f32, f32),
    inv: (f32, f32),
    len: f32,
    size: (f32, f32),
) -> (bool, f32, f32) {
    let mut t = (0.0f32, len);
    let inside =
        clip_axis(a.0, d.0, inv.0, size.0, &mut t) && clip_axis(a.1, d.1, inv.1, size.1, &mut t);
    (inside && t.0 < t.1, t.0, t.1)
}

/// Marches from `a` to `b`. Returns the light gathered on the way and the transmittance left for
/// whatever lies beyond. Outside the scene is empty space.
///
/// Matter is crossed cell by cell with the exact length of the path in each cell, so the transfer
/// equation is solved exactly for cells of constant `χ` and `S`; empty space is crossed in jumps
/// the distance field allows.
pub fn march<W: World>(world: &W, a: (f32, f32), b: (f32, f32)) -> (Vec3, f32) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = (dx * dx + dy * dy).sqrt();
    // also false when a point is not a number
    if !(len > 0.0 && len < NEVER) {
        return (DARK, 1.0);
    }
    march_along(world, a, (dx / len, dy / len), len)
}

/// The far edge of cell `c` on one axis, as a distance along the ray.
fn edge(c: i32, p: f32, v: f32, inv: f32) -> f32 {
    if v > 0.0 {
        ((c + 1) as f32 - p) * inv
    } else if v < 0.0 {
        (c as f32 - p) * inv
    } else {
        NEVER
    }
}

/// [`march`] from `a` for `len` along the unit vector `d`.
///
/// One way out of the loop (a flag, no `return` inside it): rust-gpu inlines this into a caller
/// that loops over rays, and an early return from a loop inside a loop comes out wrong.
pub fn march_along<W: World>(world: &W, a: (f32, f32), d: (f32, f32), len: f32) -> (Vec3, f32) {
    let mut light = DARK;
    let mut through = 1.0;
    let w = world.width() as i32;
    let h = world.height() as i32;
    let inv = (1.0 / d.0, 1.0 / d.1);
    let (inside, t0, t1) = clip(a, d, inv, len, (w as f32, h as f32));
    let mut running = inside;
    let mut t = t0;
    let (mut cx, mut cy) = (0i32, 0i32);
    // after a jump the cell under the ray is looked up again; a step to a neighbour is counted
    let mut landed = true;
    // A ray crosses each row and column once and jumps at most as often as it steps; the bound is
    // there so that no float surprise can hang a GPU.
    let mut left = 4 * (w + h) as u32 + 16;
    while running && left > 0 {
        left -= 1;
        if landed {
            // The cell just ahead of `t`: half a thousandth in, so a point on an edge counts as
            // the cell it is entering.
            let ahead = (t + 5e-4).min(t1);
            cx = ((a.0 + d.0 * ahead).floor() as i32).max(0).min(w - 1);
            cy = ((a.1 + d.1 * ahead).floor() as i32).max(0).min(h - 1);
            landed = false;
        }
        let i = cy as usize * w as usize + cx as usize;
        let skip = world.field(i) * CHAMFER_SAFE - CELL_SLACK;
        if skip > MIN_JUMP {
            t += skip;
            if t >= t1 {
                running = false;
            }
            landed = true;
        } else {
            let tx = edge(cx, a.0, d.0, inv.0);
            let ty = edge(cy, a.1, d.1, inv.1);
            let exit = tx.min(ty).min(t1);
            let absorption = world.absorption(i);
            if absorption > 0.0 && exit > t {
                let absorbed = 1.0 - (-absorption * (exit - t)).exp();
                light = light + world.source(i) * (absorbed * through);
                through *= 1.0 - absorbed;
                if through < BLOCKED {
                    through = 0.0;
                    running = false;
                }
            }
            if exit >= t1 {
                running = false;
            }
            t = t.max(exit);
            if tx <= ty {
                cx += if d.0 > 0.0 { 1 } else { -1 };
            }
            if ty <= tx {
                cy += if d.1 > 0.0 { 1 } else { -1 };
            }
            if cx < 0 || cy < 0 || cx >= w || cy >= h {
                running = false;
            }
        }
    }
    (light, through)
}
