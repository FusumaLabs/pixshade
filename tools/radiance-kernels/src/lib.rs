//! GPU kernels for `pixshade-radiance`.
//!
//! `trace.rs`, the solver's own source, is included verbatim and compiled by rust-gpu to WGSL, so
//! the CPU and the GPU run one implementation. Two compute entry points: `cascade` fills one
//! cascade (reading the one above), `spread` mixes cascade 0 over the pixels when it is coarser
//! than they are. Build with `just kernels`.
//!
//! Bindings (group 0): 0 `Params`, 1 the scene's cells (source rgb, absorption), 2 the distance
//! field, 3 the cascade above, 4 the values written.
#![cfg_attr(target_arch = "spirv", no_std)]
#![allow(clippy::all, dead_code, unused_imports, unused_variables)]

#[cfg(target_arch = "spirv")]
extern crate core as std;

use glam::{UVec3, Vec4};
use spirv_std::spirv;

#[path = "../../../crates/pixshade-math/src/lib.rs"]
pub mod math;
pub mod prelude {
    #[cfg(target_arch = "spirv")]
    pub use spirv_std::num_traits::Float;
}
#[path = "../../../crates/pixshade-radiance/src/trace.rs"]
pub mod trace;

use trace::{Level, Tracer, World};

/// Per-dispatch constants, all 4 bytes wide. Mirrored byte for byte by the host.
#[repr(C)]
#[derive(Copy, Clone)]
pub struct Params {
    /// Scene size in cells.
    pub w: u32,
    pub h: u32,
    /// Values to write, and how many of them one row of invocations covers.
    pub len: u32,
    pub stride: u32,
    pub spacing: f32,
    pub pad: f32,
    pub cols: u32,
    pub rows: u32,
    pub dirs: u32,
    pub group: u32,
    pub start: f32,
    pub end: f32,
    pub up_spacing: f32,
    pub up_pad: f32,
    pub up_cols: u32,
    pub up_rows: u32,
    pub up_dirs: u32,
    pub up_group: u32,
    pub up_start: f32,
    pub up_end: f32,
    pub has_up: u32,
    pub bilinear: u32,
    pub ambient_r: f32,
    pub ambient_g: f32,
    pub ambient_b: f32,
    /// Stored rays the tracer averages when it reads the cascade above (4; `dirs` for `spread`).
    pub fan: u32,
}

impl Params {
    fn level(&self) -> Level {
        Level {
            spacing: self.spacing,
            pad: self.pad,
            cols: self.cols,
            rows: self.rows,
            dirs: self.dirs,
            group: self.group,
            start: self.start,
            end: self.end,
        }
    }
    fn up(&self) -> Level {
        Level {
            spacing: self.up_spacing,
            pad: self.up_pad,
            cols: self.up_cols,
            rows: self.up_rows,
            dirs: self.up_dirs,
            group: self.up_group,
            start: self.up_start,
            end: self.up_end,
        }
    }
}

/// The scene and the cascade above, in storage buffers.
struct Buffers<'a> {
    w: u32,
    h: u32,
    dirs: u32,
    /// What the cascade above is stored as: rays per probe, and how many of them one value the
    /// tracer reads is the mean of.
    up_dirs: u32,
    fan: u32,
    cells: &'a [Vec4],
    field: &'a [f32],
    above: &'a [Vec4],
}

impl World for Buffers<'_> {
    fn width(&self) -> u32 {
        self.w
    }
    fn height(&self) -> u32 {
        self.h
    }
    fn field(&self, i: usize) -> f32 {
        self.field[i]
    }
    fn absorption(&self, i: usize) -> f32 {
        self.cells[i].w
    }
    fn source(&self, i: usize) -> math::Vec3 {
        let c = self.cells[i];
        math::vec3(c.x, c.y, c.z)
    }
    fn dir(&self, k: usize) -> (f32, f32) {
        trace::direction(k, self.dirs)
    }
    fn above(&self, i: usize) -> math::Vec3 {
        // value i of the cascade above is the mean of `fan` of its stored rays
        let per = (self.up_dirs / self.fan) as usize;
        let first = (i / per) * self.up_dirs as usize + (i % per) * self.fan as usize;
        if self.fan == 4 {
            // the cascades: four rays, written out (a loop here comes out wrong, see `trace.rs`)
            return (read(self.above, first) + read(self.above, first + 1) + read(self.above, first + 2) + read(self.above, first + 3))
                / 4.0;
        }
        let mut sum = math::vec3(0.0, 0.0, 0.0);
        let mut c = 0usize;
        while c < self.fan as usize {
            sum = sum + read(self.above, first + c);
            c += 1;
        }
        sum / self.fan as f32
    }
}

/// Stored value `i` of a buffer of rays.
fn read(rays: &[Vec4], i: usize) -> math::Vec3 {
    let v = rays[i];
    math::vec3(v.x, v.y, v.z)
}

/// One cascade: value `n` is what `Tracer::stored(n)` gives.
#[spirv(compute(threads(8, 8)))]
pub fn cascade(
    #[spirv(global_invocation_id)] id: UVec3,
    #[spirv(storage_buffer, descriptor_set = 0, binding = 0)] p: &Params,
    #[spirv(storage_buffer, descriptor_set = 0, binding = 1)] cells: &[Vec4],
    #[spirv(storage_buffer, descriptor_set = 0, binding = 2)] field: &[f32],
    #[spirv(storage_buffer, descriptor_set = 0, binding = 3)] above: &[Vec4],
    #[spirv(storage_buffer, descriptor_set = 0, binding = 4)] out: &mut [Vec4],
) {
    let n = id.y * p.stride + id.x;
    if id.x < p.stride && n < p.len {
        let world = Buffers {
            w: p.w,
            h: p.h,
            dirs: p.dirs,
            up_dirs: p.up_dirs,
            fan: p.fan,
            cells,
            field,
            above,
        };
        let tracer = Tracer {
            world: &world,
            level: p.level(),
            up: p.up(),
            has_up: p.has_up != 0,
            bilinear: p.bilinear != 0,
            ambient: math::vec3(p.ambient_r, p.ambient_g, p.ambient_b),
        };
        let c = tracer.single(n as usize);
        out[n as usize] = Vec4::new(c.x, c.y, c.z, 1.0);
    }
}

/// Cascade 0 (in `above`) mixed over the pixels: value `n` is the light at pixel `n`.
#[spirv(compute(threads(8, 8)))]
pub fn spread(
    #[spirv(global_invocation_id)] id: UVec3,
    #[spirv(storage_buffer, descriptor_set = 0, binding = 0)] p: &Params,
    #[spirv(storage_buffer, descriptor_set = 0, binding = 1)] cells: &[Vec4],
    #[spirv(storage_buffer, descriptor_set = 0, binding = 2)] field: &[f32],
    #[spirv(storage_buffer, descriptor_set = 0, binding = 3)] above: &[Vec4],
    #[spirv(storage_buffer, descriptor_set = 0, binding = 4)] out: &mut [Vec4],
) {
    let n = id.y * p.stride + id.x;
    if id.x < p.stride && n < p.len {
        let world = Buffers {
            w: p.w,
            h: p.h,
            dirs: p.dirs,
            up_dirs: p.up_dirs,
            fan: p.fan,
            cells,
            field,
            above,
        };
        let c = trace::between(&world, &p.level(), n as usize);
        out[n as usize] = Vec4::new(c.x, c.y, c.z, 1.0);
    }
}
