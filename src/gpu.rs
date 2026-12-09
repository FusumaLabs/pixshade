//! The same shaders on the GPU. `kernels.wgsl` is the output of `tools/kernels` (rust-gpu,
//! `just kernels`); this is the wgpu host: a compute pipeline per shader, run as a chain with
//! ping-pong buffers, packed to BGRA and read back.

use crate::{Chain, ShaderPalette, Vec3};
use bytemuck::{Pod, Zeroable};
use std::collections::HashMap;

const WGSL: &str = include_str!("../kernels.wgsl");

/// Mirrors `pixshade_kernels::Params` byte for byte.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Params {
    res: [f32; 2],
    time: f32,
    intensity: f32,
    bg: [f32; 4],
    fg: [f32; 4],
    a: [f32; 4],
    b: [f32; 4],
    c: [f32; 4],
}

struct Targets {
    w: u32,
    h: u32,
    params: wgpu::Buffer,
    out: wgpu::Buffer,
    read: wgpu::Buffer,
    groups: [wgpu::BindGroup; 2],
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

/// A wgpu device with the shader module and its pipelines.
#[allow(missing_debug_implementations, reason = "wgpu handles are opaque")]
pub struct Gpu {
    device: wgpu::Device,
    queue: wgpu::Queue,
    module: wgpu::ShaderModule,
    bgl: wgpu::BindGroupLayout,
    layout: wgpu::PipelineLayout,
    pipes: HashMap<String, wgpu::ComputePipeline>,
    targets: Option<Targets>,
    /// The adapter in use.
    pub adapter: String,
}

/// The WGSL entry point of a shader id. naga appends `_` to names ending in a digit.
fn entry_names() -> HashMap<String, String> {
    let mut out = HashMap::new();
    for line in WGSL.lines() {
        if let Some(rest) = line.strip_prefix("fn ")
            && rest.contains("@builtin(global_invocation_id)")
        {
            let name = rest.split('(').next().unwrap_or("");
            out.insert(name.trim_end_matches('_').to_string(), name.to_string());
        }
    }
    out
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

fn entry(binding: u32, b: &wgpu::Buffer) -> wgpu::BindGroupEntry<'_> {
    wgpu::BindGroupEntry {
        binding,
        resource: b.as_entire_binding(),
    }
}

fn col(v: Vec3) -> [f32; 4] {
    [v.x, v.y, v.z, 1.0]
}

impl Gpu {
    /// Opens the best adapter; `None` without a real GPU (software adapters do not count: the
    /// CPU path is faster than those).
    pub fn new() -> Option<Self> {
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
            label: Some("pixshade"),
            source: wgpu::ShaderSource::Wgsl(WGSL.into()),
        });
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                storage(0, true),
                storage(1, true),
                storage(2, false),
                storage(3, false),
            ],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });
        Some(Self {
            adapter: info.name,
            device,
            queue,
            module,
            bgl,
            layout,
            pipes: HashMap::new(),
            targets: None,
        })
    }

    fn pipe(&mut self, entry: &str) -> wgpu::ComputePipeline {
        if let Some(p) = self.pipes.get(entry) {
            return p.clone();
        }
        let names = entry_names();
        let real = names.get(entry).map_or(entry, String::as_str);
        let p = self
            .device
            .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some(entry),
                layout: Some(&self.layout),
                module: &self.module,
                entry_point: Some(real),
                compilation_options: Default::default(),
                cache: None,
            });
        self.pipes.insert(entry.to_string(), p.clone());
        p
    }

    fn ensure_targets(&mut self, w: u32, h: u32) {
        if self.targets.as_ref().is_some_and(|t| t.w == w && t.h == h) {
            return;
        }
        let buf = |size: u64, usage: wgpu::BufferUsages| {
            self.device.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size,
                usage,
                mapped_at_creation: false,
            })
        };
        let px = u64::from(w) * u64::from(h);
        let st = wgpu::BufferUsages::STORAGE;
        let params = buf(
            size_of::<Params>() as u64,
            st | wgpu::BufferUsages::COPY_DST,
        );
        let ping = buf(px * 16, st);
        let pong = buf(px * 16, st);
        let out = buf(px * 4, st | wgpu::BufferUsages::COPY_SRC);
        let bind = |src: &wgpu::Buffer, dst: &wgpu::Buffer| {
            self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &self.bgl,
                entries: &[
                    entry(0, &params),
                    entry(1, src),
                    entry(2, dst),
                    entry(3, &out),
                ],
            })
        };
        let groups = [bind(&pong, &ping), bind(&ping, &pong)];
        let read = buf(
            px * 4,
            wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        );
        self.targets = Some(Targets {
            w,
            h,
            params,
            out,
            read,
            groups,
        });
    }

    /// Renders `chain` and returns tightly packed **BGRA8**, `w * h * 4` bytes.
    ///
    /// # Errors
    /// When reading the result back fails.
    pub fn render(
        &mut self,
        chain: &Chain,
        w: u32,
        h: u32,
        time: f32,
        intensity: f32,
        pal: &ShaderPalette,
    ) -> Result<Vec<u8>, GpuError> {
        let (w, h) = (w.max(1), h.max(1));
        self.ensure_targets(w, h);
        let pipes: Vec<_> = chain.shaders().iter().map(|s| self.pipe(s.id)).collect();
        let pack = self.pipe("pack");
        let params = Params {
            res: [w as f32, h as f32],
            time,
            intensity: intensity.clamp(0.0, 1.0),
            bg: col(pal.bg),
            fg: col(pal.fg),
            a: col(pal.a),
            b: col(pal.b),
            c: col(pal.c),
        };
        let t = self
            .targets
            .as_ref()
            .ok_or_else(|| GpuError("no targets".into()))?;
        self.queue
            .write_buffer(&t.params, 0, bytemuck::bytes_of(&params));
        let groups = (w.div_ceil(8), h.div_ceil(8));
        let mut enc = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_compute_pass(&Default::default());
            for (i, pipe) in pipes.iter().enumerate() {
                pass.set_pipeline(pipe);
                pass.set_bind_group(0, &t.groups[i % 2], &[]);
                pass.dispatch_workgroups(groups.0, groups.1, 1);
            }
            pass.set_pipeline(&pack);
            pass.set_bind_group(0, &t.groups[pipes.len() % 2], &[]);
            pass.dispatch_workgroups(groups.0, groups.1, 1);
        }
        enc.copy_buffer_to_buffer(&t.out, 0, &t.read, 0, u64::from(w) * u64::from(h) * 4);
        self.queue.submit([enc.finish()]);
        let slice = t.read.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        let err = |e: &dyn core::fmt::Display| GpuError(e.to_string());
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .map_err(|e| err(&e))?;
        rx.recv().map_err(|e| err(&e))?.map_err(|e| err(&e))?;
        let bytes = {
            let data = t.read.slice(..).get_mapped_range().map_err(|e| err(&e))?;
            data.to_vec()
        };
        t.read.unmap();
        Ok(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_catalogue_entry_has_a_kernel() {
        let names = entry_names();
        for s in crate::catalog() {
            assert!(names.contains_key(s.id), "no GPU kernel for `{}`", s.id);
        }
        assert!(names.contains_key("pack"));
    }

    /// The point of the crate: the GPU picture is the CPU picture, give or take rounding.
    /// Skipped without an adapter.
    #[test]
    fn the_gpu_matches_the_cpu() {
        let Some(mut gpu) = Gpu::new() else {
            std::eprintln!("no GPU adapter: skipped");
            return;
        };
        let pal = ShaderPalette::cyberpunk();
        for g in crate::catalog()
            .iter()
            .filter(|s| s.kind == crate::Kind::Generator)
        {
            for p in ["vignette", "crt", "negative", "dither"] {
                if g.id == "tv_snow" {
                    continue; // a hash: one-ulp differences flip whole pixels
                }
                let chain = Chain::new(&[g.id, p]).unwrap();
                let cpu = crate::cpu::render(&chain, 64, 40, 1.3, 1.0, &pal);
                let got = gpu.render(&chain, 64, 40, 1.3, 1.0, &pal).unwrap();
                let bad = cpu
                    .iter()
                    .zip(&got)
                    .filter(|(a, b)| a.abs_diff(**b) > 8)
                    .count();
                assert!(
                    bad * 100 < cpu.len(),
                    "{}|{p}: {bad} of {} bytes differ",
                    g.id,
                    cpu.len()
                );
            }
        }
    }
}
