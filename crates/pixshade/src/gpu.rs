//! The same shaders on the GPU. `kernels.wgsl` is the output of `tools/kernels` (rust-gpu,
//! `just kernels`); this is the wgpu host: a compute pipeline per shader, run as a chain with
//! ping-pong buffers, packed to BGRA and read back ([`Gpu::render`]) or left on the GPU as a
//! texture ([`Gpu::draw`]).
//!
//! A host that draws with wgpu itself shares its device ([`Gpu::with_device`]) and samples the
//! texture of [`Gpu::draw`]: the picture never leaves the GPU.
//!
//! A pipeline takes 40 to 180 ms to compile the first time a shader is used. A host that must
//! not stall a frame compiles ahead ([`Gpu::prewarm`], [`Gpu::warm_chain`]) and keeps its old
//! picture until [`Gpu::is_ready`].
//!
//! ```no_run
//! use pixshade::{gpu::Gpu, Chain, ShaderPalette};
//!
//! let mut gpu = Gpu::new().expect("no GPU");
//! let chain = Chain::parse("neon_grid|crt").unwrap();
//! let bgra = gpu.render(&chain, 1280, 720, 1.5, 1.0, &ShaderPalette::cyberpunk()).unwrap();
//! assert_eq!(bgra.len(), 1280 * 720 * 4);
//! ```

use crate::{Chain, ShaderPalette, Vec3};
use bytemuck::{Pod, Zeroable};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

const WGSL: &str = include_str!("../kernels.wgsl");

/// The format of the texture [`Gpu::draw`] fills: the bytes of [`Gpu::pixels`] in RGBA order, not converted
/// (a view in this format shows them as they are).
pub const TEXTURE_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// Copies the packed picture (binding 3 of the kernels, one `u32` a pixel) into a texture. A buffer cannot be
/// copied to a texture unless a row is a multiple of 256 bytes, so a triangle over the target reads it instead.
const BLIT: &str = "
struct Params { res: vec2<f32> }
@group(0) @binding(0) var<storage, read> params: Params;
@group(0) @binding(1) var<storage, read> packed: array<u32>;

@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let x = f32(i32(i & 1u) * 4 - 1);
    let y = f32(i32(i >> 1u) * 4 - 1);
    return vec4<f32>(x, y, 0.0, 1.0);
}

@fragment
fn fs(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    let w = u32(params.res.x);
    let h = u32(params.res.y);
    let x = min(u32(at.x), w - 1u);
    let y = min(u32(at.y), h - 1u);
    let v = packed[y * w + x];
    let rgba = vec4<u32>((v >> 16u) & 255u, (v >> 8u) & 255u, v & 255u, v >> 24u);
    return vec4<f32>(rgba) / 255.0;
}
";

/// The pipeline of [`BLIT`], made the first time [`Gpu::draw`] runs.
struct Blit {
    layout: wgpu::BindGroupLayout,
    pipe: wgpu::RenderPipeline,
}

/// The texture of one size, made the first time [`Gpu::draw`] runs at that size.
struct Picture {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    group: wgpu::BindGroup,
}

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
    bytes: Vec<u8>,
    picture: Option<Picture>,
    /// Bind groups for the ping-pong pair, built once per size:
    /// `[0]` reads pong and writes ping, `[1]` the reverse.
    groups: [wgpu::BindGroup; 2],
}

type Pipes = Arc<Mutex<HashMap<String, wgpu::ComputePipeline>>>;

/// Why the GPU path failed.
#[derive(Debug)]
pub struct GpuError(pub String);

impl core::fmt::Display for GpuError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "gpu: {}", self.0)
    }
}
impl std::error::Error for GpuError {}

fn col(v: Vec3) -> [f32; 4] {
    [v.x, v.y, v.z, 1.0]
}

/// Everything needed to compile pipelines, detached from the `Gpu` so a
/// background thread can warm them while frames keep rendering.
#[derive(Clone)]
struct Compiler {
    device: wgpu::Device,
    module: wgpu::ShaderModule,
    layout: wgpu::PipelineLayout,
    entries: Arc<HashMap<String, String>>,
    pipes: Pipes,
}

impl Compiler {
    /// The pipeline for `entry`, compiled on first use. The cache lock is
    /// never held while compiling, so lookups of ready pipelines never wait.
    fn get(&self, entry: &str) -> wgpu::ComputePipeline {
        if let Some(p) = self
            .pipes
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(entry)
        {
            return p.clone();
        }
        let real = self.entries.get(entry).map_or(entry, String::as_str);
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
        self.pipes
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .entry(entry.to_string())
            .or_insert(p)
            .clone()
    }
}

/// A wgpu device with the shader module and its pipelines.
#[allow(missing_debug_implementations, reason = "wgpu handles are opaque")]
pub struct Gpu {
    device: wgpu::Device,
    queue: wgpu::Queue,
    module: wgpu::ShaderModule,
    bgl: wgpu::BindGroupLayout,
    layout: wgpu::PipelineLayout,
    pipes: Pipes,
    /// Ids being compiled by a background thread.
    pending: Arc<Mutex<std::collections::HashSet<String>>>,
    entries: Arc<HashMap<String, String>>,
    targets: Option<Targets>,
    blit: Option<Blit>,
    /// Name of the adapter in use.
    pub adapter: String,
}

/// Shader id → WGSL entry point. naga appends `_` to names that end in a digit
/// (`pico16` becomes `pico16_`), so read the real names from the module.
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

impl Gpu {
    /// Opens the best adapter; `None` without a real GPU (software adapters do not count).
    pub fn new() -> Option<Self> {
        // `PIXSHADE_GPU=0` pretends there is no adapter (for testing the CPU fallback).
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
        // A software rasteriser (llvmpipe, WARP, ...) is slower than the CPU path.
        if matches!(info.device_type, wgpu::DeviceType::Cpu) {
            return None;
        }
        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).ok()?;
        Some(Self::with_device(device, queue, info.name))
    }

    /// The shaders on a device the host already has, so [`Gpu::draw`]'s texture can be sampled by the host's own
    /// pipelines with no read-back. `adapter` is only a name for logs. The device needs nothing beyond the
    /// defaults (compute shaders and storage buffers).
    pub fn with_device(
        device: wgpu::Device,
        queue: wgpu::Queue,
        adapter: impl Into<String>,
    ) -> Self {
        let adapter = adapter.into();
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
        Self {
            adapter,
            device,
            queue,
            module,
            bgl,
            layout,
            pipes: Arc::default(),
            pending: Arc::default(),
            entries: Arc::new(entry_names()),
            targets: None,
            blit: None,
        }
    }

    /// The device the shaders run on.
    pub fn device(&self) -> &wgpu::Device {
        &self.device
    }

    /// The queue of [`Gpu::device`].
    pub fn queue(&self) -> &wgpu::Queue {
        &self.queue
    }

    fn compiler(&self) -> Compiler {
        Compiler {
            device: self.device.clone(),
            module: self.module.clone(),
            layout: self.layout.clone(),
            entries: self.entries.clone(),
            pipes: self.pipes.clone(),
        }
    }

    /// Compiles the pipelines for `ids` on a background thread, so the first
    /// frame that uses them does not stall (a pipeline takes 40-180 ms).
    /// Rendering carries on meanwhile; ids are compiled in the order given.
    pub fn prewarm<I: IntoIterator<Item = String>>(&self, ids: I) {
        let c = self.compiler();
        let ids: Vec<String> = ids.into_iter().collect();
        let _ = std::thread::Builder::new()
            .name("pixshade-gpu-warm".into())
            .spawn(move || {
                c.get("pack");
                for id in ids {
                    c.get(&id);
                }
            });
    }

    /// Whether every pipeline `chain` needs is already compiled, so rendering
    /// it will not stall on shader compilation.
    pub fn is_ready(&self, chain: &Chain) -> bool {
        let pipes = self.pipes.lock().unwrap_or_else(PoisonError::into_inner);
        pipes.contains_key("pack") && chain.shaders().iter().all(|s| pipes.contains_key(s.id))
    }

    /// Compile what `chain` needs on a background thread (at most one thread
    /// at a time per missing id). Use with [`Gpu::is_ready`]: keep showing
    /// the old picture until it is.
    pub fn warm_chain(&self, chain: &Chain) {
        let missing: Vec<String> = {
            let pipes = self.pipes.lock().unwrap_or_else(PoisonError::into_inner);
            chain
                .shaders()
                .iter()
                .map(|s| s.id)
                .chain(["pack"])
                .filter(|id| !pipes.contains_key(*id))
                .map(str::to_string)
                .collect()
        };
        let mut pending = self.pending.lock().unwrap_or_else(PoisonError::into_inner);
        let todo: Vec<String> = missing
            .into_iter()
            .filter(|id| pending.insert(id.clone()))
            .collect();
        drop(pending);
        if todo.is_empty() {
            return;
        }
        let c = self.compiler();
        let pending = self.pending.clone();
        let _ = std::thread::Builder::new()
            .name("pixshade-gpu-warm".into())
            .spawn(move || {
                for id in todo {
                    c.get(&id);
                    pending
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .remove(&id);
                }
            });
    }

    /// [`Gpu::prewarm`] for the whole catalogue.
    pub fn prewarm_all(&self) {
        self.prewarm(crate::catalog().iter().map(|s| s.id.to_string()));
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
        let px = (w as u64) * (h as u64);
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
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: params.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: src.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: dst.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: out.as_entire_binding(),
                    },
                ],
            })
        };
        let groups = [bind(&pong, &ping), bind(&ping, &pong)];
        self.targets = Some(Targets {
            w,
            h,
            params,
            out,
            read: buf(
                px * 4,
                wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            ),
            bytes: Vec::new(),
            picture: None,
            groups,
        });
    }

    /// Renders `chain` and returns tightly packed **BGRA8** bytes, `w * h * 4` long.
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
    ) -> Result<&[u8], GpuError> {
        self.run(chain, w, h, time, intensity, pal)?;
        Ok(self.pixels())
    }

    /// The picture of the last successful [`render`](Self::render) or [`run`](Self::run); empty
    /// before the first.
    pub fn pixels(&self) -> &[u8] {
        self.targets.as_ref().map_or(&[], |t| &t.bytes)
    }

    /// [`render`](Self::render) without borrowing the result: read it with [`pixels`](Self::pixels).
    ///
    /// # Errors
    /// When reading the result back fails.
    pub fn run(
        &mut self,
        chain: &Chain,
        w: u32,
        h: u32,
        time: f32,
        intensity: f32,
        pal: &ShaderPalette,
    ) -> Result<(), GpuError> {
        let (w, h) = (w.max(1), h.max(1));
        let mut enc = self.encode(chain, w, h, time, intensity, pal);
        let t = self.targets.as_mut().expect("targets");
        let len = (w as u64) * (h as u64) * 4;
        enc.copy_buffer_to_buffer(&t.out, 0, &t.read, 0, len);
        self.queue.submit([enc.finish()]);

        let slice = t.read.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .map_err(|e| GpuError(e.to_string()))?;
        rx.recv()
            .map_err(|e| GpuError(e.to_string()))?
            .map_err(|e| GpuError(e.to_string()))?;
        {
            let data = t
                .read
                .slice(..)
                .get_mapped_range()
                .map_err(|e| GpuError(e.to_string()))?;
            t.bytes.clear();
            t.bytes.extend_from_slice(&data);
        }
        t.read.unmap();
        Ok(())
    }

    /// Renders `chain` into a texture ([`TEXTURE_FORMAT`], `w` by `h`) and returns it: nothing is read back and
    /// nothing waits for the GPU. The texture is this object's and is drawn over by the next call; one of another
    /// size replaces it. It can be sampled, and copied from.
    ///
    /// [`Gpu::pixels`] is not changed by it.
    pub fn draw(
        &mut self,
        chain: &Chain,
        w: u32,
        h: u32,
        time: f32,
        intensity: f32,
        pal: &ShaderPalette,
    ) -> &wgpu::Texture {
        let (w, h) = (w.max(1), h.max(1));
        let mut enc = self.encode(chain, w, h, time, intensity, pal);
        self.ensure_picture(w, h);
        let blit = self.blit.as_ref().expect("the blit pipeline");
        let picture = self
            .targets
            .as_ref()
            .and_then(|t| t.picture.as_ref())
            .expect("the picture");
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("pixshade picture"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &picture.view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&blit.pipe);
            pass.set_bind_group(0, &picture.group, &[]);
            pass.draw(0..3, 0..1);
        }
        self.queue.submit([enc.finish()]);
        &picture.texture
    }

    /// The view of the texture of the last [`draw`](Self::draw); `None` before the first, and after a
    /// [`render`](Self::render) of another size.
    pub fn view(&self) -> Option<&wgpu::TextureView> {
        self.targets.as_ref()?.picture.as_ref().map(|p| &p.view)
    }

    /// The chain and the packing, encoded and not submitted: the packed picture is in `targets.out`.
    fn encode(
        &mut self,
        chain: &Chain,
        w: u32,
        h: u32,
        time: f32,
        intensity: f32,
        pal: &ShaderPalette,
    ) -> wgpu::CommandEncoder {
        self.ensure_targets(w, h);
        let comp = self.compiler();
        let pipes: Vec<wgpu::ComputePipeline> =
            chain.shaders().iter().map(|s| comp.get(s.id)).collect();
        let pack = comp.get("pack");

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
        let t = self.targets.as_ref().expect("targets");
        self.queue
            .write_buffer(&t.params, 0, bytemuck::bytes_of(&params));

        let groups = (w.div_ceil(8), h.div_ceil(8));
        let mut enc = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_compute_pass(&Default::default());
            // Ping-pong: the generator writes `ping`; each effect reads the
            // last result and writes the other buffer.
            for (i, pipe) in pipes.iter().enumerate() {
                pass.set_pipeline(pipe);
                pass.set_bind_group(0, &t.groups[i % 2], &[]);
                pass.dispatch_workgroups(groups.0, groups.1, 1);
            }
            // The last result is in the buffer the next group reads.
            pass.set_pipeline(&pack);
            pass.set_bind_group(0, &t.groups[pipes.len() % 2], &[]);
            pass.dispatch_workgroups(groups.0, groups.1, 1);
        }
        enc
    }

    /// The texture of the current size and the pipeline that fills it, made once each.
    fn ensure_picture(&mut self, w: u32, h: u32) {
        let blit = self.blit.get_or_insert_with(|| {
            let module = self
                .device
                .create_shader_module(wgpu::ShaderModuleDescriptor {
                    label: Some("pixshade blit"),
                    source: wgpu::ShaderSource::Wgsl(BLIT.into()),
                });
            let entry = |binding| wgpu::BindGroupLayoutEntry {
                visibility: wgpu::ShaderStages::FRAGMENT,
                ..storage(binding, true)
            };
            let layout = self
                .device
                .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                    label: None,
                    entries: &[entry(0), entry(1)],
                });
            let pipeline_layout =
                self.device
                    .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                        label: None,
                        bind_group_layouts: &[Some(&layout)],
                        immediate_size: 0,
                    });
            let pipe = self
                .device
                .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                    label: Some("pixshade blit"),
                    layout: Some(&pipeline_layout),
                    vertex: wgpu::VertexState {
                        module: &module,
                        entry_point: Some("vs"),
                        compilation_options: Default::default(),
                        buffers: &[],
                    },
                    primitive: wgpu::PrimitiveState::default(),
                    depth_stencil: None,
                    multisample: wgpu::MultisampleState::default(),
                    fragment: Some(wgpu::FragmentState {
                        module: &module,
                        entry_point: Some("fs"),
                        compilation_options: Default::default(),
                        targets: &[Some(TEXTURE_FORMAT.into())],
                    }),
                    multiview_mask: None,
                    cache: None,
                });
            Blit { layout, pipe }
        });
        let t = self.targets.as_mut().expect("targets");
        if t.picture.is_some() {
            return;
        }
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("pixshade picture"),
            size: wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: TEXTURE_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &blit.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: t.params.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: t.out.as_entire_binding(),
                },
            ],
        });
        t.picture = Some(Picture {
            texture,
            view,
            group,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Skipped without an adapter (CI runners usually have none).
    fn gpu() -> Option<Gpu> {
        let g = Gpu::new();
        if g.is_none() {
            std::eprintln!("no GPU adapter: skipped");
        }
        g
    }

    #[test]
    fn every_catalogue_entry_has_a_kernel() {
        let names = entry_names();
        for s in crate::catalog() {
            assert!(names.contains_key(s.id), "no GPU kernel for `{}`", s.id);
        }
        assert!(names.contains_key("pack"));
    }

    /// Every shader draws something finite and not a flat colour.
    #[test]
    fn every_shader_renders_a_varied_picture() {
        let Some(mut gpu) = gpu() else { return };
        let pal = ShaderPalette::cyberpunk();
        let (w, h) = (48u32, 27u32);
        for s in crate::catalog() {
            let chain = if s.is_generator() {
                Chain::new(&[s.id])
            } else {
                Chain::new(&["test_pattern", s.id])
            }
            .expect("a chain");
            let out = gpu
                .render(&chain, w, h, 1.7, 1.0, &pal)
                .expect("a render")
                .to_vec();
            assert_eq!(out.len(), (w * h * 4) as usize, "{}", s.id);
            let first = &out[..3];
            let varied = out
                .chunks(4)
                .any(|p| (0..3).any(|i| p[i].abs_diff(first[i]) > 6));
            assert!(varied, "{} is a flat colour", s.id);
        }
    }

    #[test]
    fn animated_generators_change_over_time() {
        let Some(mut gpu) = gpu() else { return };
        let pal = ShaderPalette::cyberpunk();
        for id in [
            "neon_grid",
            "digital_rain",
            "starfield",
            "m3_blobs",
            "platformer",
        ] {
            let chain = Chain::new(&[id]).expect("a chain");
            let a = gpu
                .render(&chain, 40, 24, 0.0, 1.0, &pal)
                .expect("a render")
                .to_vec();
            let b = gpu
                .render(&chain, 40, 24, 2.3, 1.0, &pal)
                .expect("a render")
                .to_vec();
            assert_ne!(a, b, "{id} is static");
        }
    }

    /// The bytes of a texture, read back for a test: `w` is a multiple of 64 so a row needs no padding.
    fn read(gpu: &Gpu, texture: &wgpu::Texture, w: u32, h: u32) -> Vec<u8> {
        let size = u64::from(w) * u64::from(h) * 4;
        let buffer = gpu.device().create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut enc = gpu.device().create_command_encoder(&Default::default());
        enc.copy_texture_to_buffer(
            texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(w * 4),
                    rows_per_image: Some(h),
                },
            },
            wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
        );
        gpu.queue().submit([enc.finish()]);
        buffer
            .slice(..)
            .map_async(wgpu::MapMode::Read, |r| r.expect("a mapped buffer"));
        gpu.device()
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("a poll");
        let range = buffer.slice(..).get_mapped_range().expect("a range");
        range.to_vec()
    }

    /// The texture of `draw` holds the picture `render` reads back, in RGBA order, at an odd height and after a
    /// change of size and of chain.
    #[test]
    fn the_texture_holds_the_picture_that_is_read_back() {
        let Some(mut gpu) = gpu() else { return };
        let pal = ShaderPalette::cyberpunk();
        for (chain, w, h) in [
            ("neon_grid|crt", 64u32, 27u32),
            ("plasma", 128, 40),
            ("bars|negative", 128, 40),
        ] {
            let chain = Chain::parse(chain).expect("a chain");
            let texture = gpu.draw(&chain, w, h, 1.7, 1.0, &pal).clone();
            assert_eq!(
                (texture.width(), texture.height(), texture.format()),
                (w, h, TEXTURE_FORMAT)
            );
            assert!(gpu.view().is_some());
            let rgba = read(&gpu, &texture, w, h);
            let bgra = gpu.render(&chain, w, h, 1.7, 1.0, &pal).expect("a render");
            assert_eq!(rgba.len(), bgra.len());
            let first = &rgba[..3];
            assert!(
                rgba.chunks(4)
                    .any(|p| (0..3).any(|i| p[i].abs_diff(first[i]) > 6)),
                "a flat picture"
            );
            for (i, (t, b)) in rgba.chunks(4).zip(bgra.chunks(4)).enumerate() {
                assert_eq!(
                    [t[0], t[1], t[2], t[3]],
                    [b[2], b[1], b[0], b[3]],
                    "pixel {i} of {w}x{h}"
                );
            }
        }
    }

    /// `draw` leaves the bytes of the last `render` alone, and a host's own device does the same work.
    #[test]
    fn a_host_device_is_shared_and_drawing_leaves_the_bytes() {
        let Some(first) = gpu() else { return };
        let mut gpu = Gpu::with_device(first.device().clone(), first.queue().clone(), "host");
        assert_eq!(gpu.adapter, "host");
        assert!(gpu.view().is_none());
        let pal = ShaderPalette::cyberpunk();
        let chain = Chain::parse("plasma").expect("a chain");
        let before = gpu
            .render(&chain, 64, 16, 0.0, 1.0, &pal)
            .expect("a render")
            .to_vec();
        let texture = gpu.draw(&chain, 64, 16, 2.3, 1.0, &pal).clone();
        assert_eq!(gpu.pixels(), &before[..]);
        let moved = read(&gpu, &texture, 64, 16);
        assert!(
            moved
                .chunks(4)
                .zip(before.chunks(4))
                .any(|(t, b)| t[0] != b[2] || t[1] != b[1]),
            "time did not move"
        );
    }

    /// Drawing twice at two sizes returns a texture of each size, and `view` follows the last.
    #[test]
    fn draw_twice_at_two_sizes_gives_textures_of_those_sizes() {
        let Some(mut gpu) = gpu() else { return };
        let pal = ShaderPalette::cyberpunk();
        let chain = Chain::parse("plasma").expect("a chain");
        for (w, h) in [(48u32, 20u32), (80, 33), (48, 20)] {
            let t = gpu.draw(&chain, w, h, 0.5, 1.0, &pal);
            assert_eq!((t.width(), t.height()), (w, h));
            assert!(gpu.view().is_some());
        }
    }

    #[test]
    fn a_chain_is_ready_once_it_was_rendered_or_warmed() {
        let Some(mut gpu) = gpu() else { return };
        let pal = ShaderPalette::cyberpunk();
        let (first, second) = (
            Chain::parse("bars|negative").expect("a chain"),
            Chain::parse("plasma|vignette").expect("a chain"),
        );
        assert!(!gpu.is_ready(&first));
        assert!(gpu.pixels().is_empty());
        gpu.run(&first, 8, 8, 0.0, 1.0, &pal).expect("a render");
        assert!(gpu.is_ready(&first));
        assert_eq!(gpu.pixels().len(), 8 * 8 * 4);
        assert!(!gpu.is_ready(&second));
        gpu.warm_chain(&second);
        let t = std::time::Instant::now();
        while !gpu.is_ready(&second) {
            assert!(t.elapsed().as_secs() < 60, "warming never finished");
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    }
}
