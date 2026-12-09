//! The solver on the GPU through wgpu: the same `trace.rs` as the CPU, compiled by rust-gpu
//! (`tools/radiance-kernels`, `just kernels`) to `kernels.wgsl`.
//!
//! One compute dispatch per cascade, top down, then one to spread cascade 0 over the pixels when
//! it is coarser than they are. The distance field is built on the CPU (two cheap passes) and
//! uploaded with the scene.

use crate::trace::Level;
use crate::{Cascades, Merge, Scene, Vec3};
use bytemuck::{Pod, Zeroable};

const WGSL: &str = include_str!("../kernels.wgsl");

/// Values one row of invocations covers; a dispatch is this wide and as tall as it needs.
const STRIDE: u32 = 2048;

/// Mirrors `pixshade_radiance_kernels::Params` field by field.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Params {
    w: u32,
    h: u32,
    len: u32,
    stride: u32,
    level: [u32; 8],
    up: [u32; 8],
    has_up: u32,
    bilinear: u32,
    ambient: [f32; 3],
    fan: u32,
}

/// The eight words of a [`Level`], in the order the kernel's `Params` has them.
fn words(l: &Level) -> [u32; 8] {
    [
        l.spacing.to_bits(),
        l.pad.to_bits(),
        l.cols,
        l.rows,
        l.dirs,
        l.group,
        l.start.to_bits(),
        l.end.to_bits(),
    ]
}

/// The scene as the kernels read it: source colour and absorption per cell.
fn cells(scene: &Scene) -> Vec<[f32; 4]> {
    let w = scene.width() as usize;
    (0..w * scene.height() as usize)
        .map(|i| {
            let cell = scene.cell((i % w) as u32, (i / w) as u32);
            [cell.source.x, cell.source.y, cell.source.z, cell.absorption]
        })
        .collect()
}

/// Why the GPU path failed.
#[derive(Debug)]
pub struct GpuError(pub String);

impl core::fmt::Display for GpuError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "gpu: {}", self.0)
    }
}
impl std::error::Error for GpuError {}

fn err(e: impl core::fmt::Display) -> GpuError {
    GpuError(e.to_string())
}

/// A wgpu device with the two pipelines of the solver.
#[allow(missing_debug_implementations, reason = "wgpu handles are opaque")]
pub struct Gpu {
    device: wgpu::Device,
    queue: wgpu::Queue,
    bgl: wgpu::BindGroupLayout,
    cascade: wgpu::ComputePipeline,
    spread: wgpu::ComputePipeline,
    /// Name of the adapter in use.
    pub adapter: String,
}

fn storage(binding: u32, read_only: bool) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::COMPUTE,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Storage { read_only },
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

impl Gpu {
    /// Opens the best adapter; `None` without a real GPU (a software rasteriser is slower than the
    /// CPU path) or when `PIXSHADE_GPU=0`.
    pub fn new() -> Option<Self> {
        if std::env::var("PIXSHADE_GPU").is_ok_and(|v| v == "0") {
            return None;
        }
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        }))
        .ok()?;
        let info = adapter.get_info();
        if matches!(info.device_type, wgpu::DeviceType::Cpu) {
            return None;
        }
        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).ok()?;
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("pixshade-radiance"),
            source: wgpu::ShaderSource::Wgsl(WGSL.into()),
        });
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                storage(0, true),
                storage(1, true),
                storage(2, true),
                storage(3, true),
                storage(4, false),
            ],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });
        let pipe = |entry: &str| {
            device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some(entry),
                layout: Some(&layout),
                module: &module,
                entry_point: Some(entry),
                compilation_options: Default::default(),
                cache: None,
            })
        };
        Some(Self {
            cascade: pipe("cascade"),
            spread: pipe("spread"),
            adapter: info.name,
            device,
            queue,
            bgl,
        })
    }

    fn buffer(&self, size: usize, usage: wgpu::BufferUsages) -> wgpu::Buffer {
        self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: (size.max(16)) as u64,
            usage,
            mapped_at_creation: false,
        })
    }

    /// Solves `scene` laid out as `levels` (finest first), with `field` its distance field.
    ///
    /// # Errors
    /// When reading the result back fails.
    pub fn solve(
        &mut self,
        scene: &Scene,
        field: &[f32],
        levels: &[Level],
        c: &Cascades,
        out: &mut Vec<Vec3>,
    ) -> Result<(), GpuError> {
        let (w, h) = (scene.width(), scene.height());
        let st = wgpu::BufferUsages::STORAGE;
        let src = st | wgpu::BufferUsages::COPY_SRC;
        let cells = cells(scene);
        let cells_b = self.buffer(cells.len() * 16, st | wgpu::BufferUsages::COPY_DST);
        self.queue
            .write_buffer(&cells_b, 0, bytemuck::cast_slice(&cells));
        let field_b = self.buffer(field.len() * 4, st | wgpu::BufferUsages::COPY_DST);
        self.queue
            .write_buffer(&field_b, 0, bytemuck::cast_slice(field));
        let widest = levels
            .iter()
            .map(|l| l.probes() * l.dirs as usize)
            .max()
            .unwrap_or(1);
        let pong = [self.buffer(widest * 16, src), self.buffer(widest * 16, src)];
        let nothing = self.buffer(16, st);
        let mut enc = self.device.create_command_encoder(&Default::default());
        let mut keep = Vec::new();
        // the buffer that holds the cascade just traced, once there is one
        let mut last: Option<usize> = None;
        let mut dispatch = |enc: &mut wgpu::CommandEncoder,
                            pipe: &wgpu::ComputePipeline,
                            params: Params,
                            above: &wgpu::Buffer,
                            into: &wgpu::Buffer| {
            let p = self.buffer(
                size_of::<Params>(),
                wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            );
            self.queue.write_buffer(&p, 0, bytemuck::bytes_of(&params));
            let bind = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &self.bgl,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: p.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: cells_b.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: field_b.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: above.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 4,
                        resource: into.as_entire_binding(),
                    },
                ],
            });
            let rows = params.len.div_ceil(params.stride);
            let mut pass = enc.begin_compute_pass(&Default::default());
            pass.set_pipeline(pipe);
            pass.set_bind_group(0, &bind, &[]);
            pass.dispatch_workgroups(params.stride.div_ceil(8), rows.div_ceil(8), 1);
            drop(pass);
            keep.push((p, bind));
        };
        // every cascade is traced one ray per invocation and holds `probes × dirs` rays
        for (n, level) in levels.iter().enumerate().rev() {
            let (src, dst) = match last {
                None => (&nothing, &pong[0]),
                Some(l) => (&pong[l], &pong[1 - l]),
            };
            let len = (level.probes() * level.dirs as usize) as u32;
            let params = Params {
                w,
                h,
                len,
                stride: STRIDE.min(len),
                level: words(level),
                up: words(levels.get(n + 1).unwrap_or(level)),
                has_up: u32::from(last.is_some()),
                bilinear: u32::from(c.merge == Merge::Bilinear),
                ambient: [c.ambient.x, c.ambient.y, c.ambient.z],
                fan: 4,
            };
            dispatch(&mut enc, &self.cascade, params, src, dst);
            last = Some(last.map_or(0, |l| 1 - l));
        }
        // the light at each pixel: the mean of cascade 0's rays at the probes around it
        let last = last.unwrap_or(0);
        let first = &levels[0];
        let count = w as usize * h as usize;
        let len = count as u32;
        let params = Params {
            w,
            h,
            len,
            stride: STRIDE.min(len),
            level: words(first),
            up: words(first),
            has_up: 0,
            bilinear: 0,
            ambient: [0.0; 3],
            fan: first.dirs,
        };
        let spread = self.buffer(count * 16, src);
        dispatch(&mut enc, &self.spread, params, &pong[last], &spread);
        let result = &spread;
        self.read_back(result, count, enc, out)
    }

    /// Copies `count` values out of `buffer` (after `enc`'s passes) into `out`.
    fn read_back(
        &self,
        buffer: &wgpu::Buffer,
        count: usize,
        mut enc: wgpu::CommandEncoder,
        out: &mut Vec<Vec3>,
    ) -> Result<(), GpuError> {
        let read = self.buffer(
            count * 16,
            wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        );
        enc.copy_buffer_to_buffer(buffer, 0, &read, 0, (count * 16) as u64);
        self.queue.submit([enc.finish()]);
        let slice = read.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .map_err(err)?;
        rx.recv().map_err(err)?.map_err(err)?;
        {
            let data = slice.get_mapped_range().map_err(err)?;
            let px: &[[f32; 4]] = bytemuck::cast_slice(&data);
            out.clear();
            out.extend(px.iter().map(|p| Vec3 {
                x: p[0],
                y: p[1],
                z: p[2],
            }));
        }
        read.unmap();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Cell, Solver, vec3};

    /// Skipped without an adapter (CI runners usually have none).
    fn gpu() -> Option<Gpu> {
        let g = Gpu::new();
        if g.is_none() {
            std::println!("no GPU: skipped");
        }
        g
    }

    fn scene(n: u32) -> Scene {
        let mut s = Scene::new(n, n * 3 / 4);
        let f = n as f32;
        s.fill_disc(
            f * 0.2,
            f * 0.35,
            f * 0.05,
            Cell::light(vec3(1.0, 0.7, 0.3)),
        );
        s.fill_disc(f * 0.8, f * 0.2, f * 0.03, Cell::light(vec3(0.2, 0.5, 1.0)));
        s.fill_rect(f * 0.45, f * 0.1, f * 0.47, f * 0.6, Cell::wall());
        s.fill_rect(f * 0.6, f * 0.4, f * 0.7, f * 0.5, Cell::wall());
        s.fill_rect(
            f * 0.1,
            f * 0.55,
            f * 0.4,
            f * 0.7,
            Cell::glow(vec3(0.5, 0.5, 0.1), 0.08),
        );
        s
    }

    /// The GPU's answer for `s`, laid out as the solver lays it out.
    fn on_gpu(g: &mut Gpu, s: &Scene, c: &Cascades) -> Vec<Vec3> {
        let mut field = Vec::new();
        crate::distance_field(s, &mut field);
        let c = c.sanitized();
        let mut levels = Vec::new();
        let mut reach = (s.width() as f32 - 0.5, s.height() as f32 - 0.5);
        for i in 0..c.count(s.width(), s.height()) {
            let l = crate::layout(&c, i, reach);
            reach = l.probe_centre(l.probes() - 1);
            levels.push(l);
        }
        let mut got = Vec::new();
        g.solve(s, &field, &levels, &c, &mut got).unwrap();
        got
    }

    #[test]
    fn the_gpu_solves_what_the_cpu_solves() {
        let Some(mut g) = gpu() else { return };
        let fine = |c: Cascades| Cascades {
            merge: Merge::Bilinear,
            ..c
        };
        for (n, c) in [
            // one long cascade: only the march
            (
                97,
                Cascades {
                    interval: 1000.0,
                    directions: 64,
                    ..Cascades::default()
                },
            ),
            (
                97,
                Cascades {
                    interval: 30.0,
                    ..Cascades::default()
                },
            ),
            (
                97,
                Cascades {
                    interval: 8.0,
                    ..Cascades::default()
                },
            ),
            (
                97,
                Cascades {
                    interval: 1000.0,
                    directions: 64,
                    spacing: 2,
                    ..Cascades::default()
                },
            ),
            (97, Cascades::default()),
            (
                96,
                Cascades {
                    spacing: 2,
                    ..Cascades::default()
                },
            ),
            (80, fine(Cascades::default())),
            (
                101,
                fine(Cascades {
                    spacing: 2,
                    ambient: vec3(0.1, 0.1, 0.2),
                    ..Cascades::default()
                }),
            ),
        ] {
            let s = scene(n);
            let want = Solver::with_threads(1).solve(&s, &c).to_vec();
            let got = on_gpu(&mut g, &s, &c);
            assert_eq!(got.len(), want.len());
            let bright = want.iter().map(|v| v.x).fold(0.0f32, f32::max);
            assert!(bright > 0.5, "the scene is lit");
            // a ray that grazes a cell edge may go either side on the GPU: one ray of 64 is 1.6 %
            let mean = got
                .iter()
                .zip(&want)
                .map(|(a, b)| (a.x - b.x).abs())
                .sum::<f32>()
                / want.len() as f32;
            let worst = got
                .iter()
                .zip(&want)
                .map(|(a, b)| (a.x - b.x).abs())
                .fold(0.0f32, f32::max);
            // a ray that grazes a cell edge may go either side on the GPU: one ray of 64 is 1.6 %
            let tol = if c.directions == 64 { 3e-3 } else { 1e-4 };
            assert!(mean < tol, "{c:?}: mean difference {mean}");
            assert!(worst < 0.1 * bright, "{c:?}: worst {worst} of {bright}");
        }
    }

    #[test]
    fn a_solver_picks_the_gpu_for_big_scenes_only() {
        let Some(_) = gpu() else { return };
        let mut solver = Solver::new();
        solver.solve(&scene(64), &Cascades::default());
        assert!(!solver.uses_gpu(), "small: CPU");
        solver.solve(&scene(256), &Cascades::default());
        assert!(solver.uses_gpu(), "big: GPU");
        let mut cpu = Solver::with_threads(1);
        cpu.solve(&scene(256), &Cascades::default());
        assert!(!cpu.uses_gpu());
    }
}
