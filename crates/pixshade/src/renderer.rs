//! [`Renderer`]: GPU first, CPU as the fallback. There is deliberately no way to choose.

#[cfg(feature = "gpu")]
use crate::gpu::Gpu;
use crate::{Chain, ShaderPalette, cpu};

/// Renders at most this many pixels on the CPU; larger requests are rendered smaller and scaled
/// up, so a machine without a GPU stays responsive.
pub const CPU_MAX_PIXELS: u32 = 640 * 360;

/// Renders shader chains on the GPU when a real adapter exists (feature `gpu`), else on the CPU.
#[allow(missing_debug_implementations, reason = "wgpu handles are opaque")]
#[derive(Default)]
pub struct Renderer {
    #[cfg(feature = "gpu")]
    gpu: Option<Gpu>,
    cpu_out: Vec<u8>,
}

impl Renderer {
    /// Opens the GPU if there is a real one; without the feature `gpu` this is the CPU.
    pub fn new() -> Self {
        Self {
            #[cfg(feature = "gpu")]
            gpu: Gpu::new(),
            cpu_out: Vec::new(),
        }
    }

    /// A renderer that never touches a GPU.
    pub fn cpu() -> Self {
        Self::default()
    }

    /// A renderer on an already opened (or absent) GPU.
    #[cfg(feature = "gpu")]
    pub fn from_gpu(gpu: Option<Gpu>) -> Self {
        Self {
            gpu,
            cpu_out: Vec::new(),
        }
    }

    /// Whether renders run on the GPU.
    pub fn uses_gpu(&self) -> bool {
        #[cfg(feature = "gpu")]
        return self.gpu.is_some();
        #[cfg(not(feature = "gpu"))]
        false
    }

    /// The GPU, for callers that warm pipelines. `None` when rendering on the CPU.
    #[cfg(feature = "gpu")]
    pub fn gpu(&mut self) -> Option<&mut Gpu> {
        self.gpu.as_mut()
    }

    /// Renders `chain` to packed **BGRA8**, `w * h * 4` bytes (a size of 0 counts as 1). A failing
    /// GPU render falls back to the CPU.
    pub fn render(
        &mut self,
        chain: &Chain,
        w: u32,
        h: u32,
        time: f32,
        intensity: f32,
        pal: &ShaderPalette,
    ) -> &[u8] {
        let (w, h) = (w.max(1), h.max(1));
        #[cfg(feature = "gpu")]
        if let Some(g) = self.gpu.as_mut()
            && g.run(chain, w, h, time, intensity, pal).is_ok()
        {
            return g.pixels();
        }
        self.cpu_out = render_cpu(chain, w, h, time, intensity, pal);
        &self.cpu_out
    }
}

/// The CPU path: small enough requests directly, larger ones at reduced size, scaled up.
fn render_cpu(
    chain: &Chain,
    w: u32,
    h: u32,
    time: f32,
    intensity: f32,
    pal: &ShaderPalette,
) -> Vec<u8> {
    if u64::from(w) * u64::from(h) <= u64::from(CPU_MAX_PIXELS) {
        return cpu::render(chain, w, h, time, intensity, pal);
    }
    let k = (f64::from(CPU_MAX_PIXELS) / (f64::from(w) * f64::from(h))).sqrt();
    let (sw, sh) = (
        ((f64::from(w) * k) as u32).max(1),
        ((f64::from(h) * k) as u32).max(1),
    );
    let small = cpu::render(chain, sw, sh, time, intensity, pal);
    let mut out = Vec::with_capacity(w as usize * h as usize * 4);
    for y in 0..h as usize {
        let sy = y * sh as usize / h as usize;
        for x in 0..w as usize {
            let sx = x * sw as usize / w as usize;
            let i = (sy * sw as usize + sx) * 4;
            out.extend_from_slice(&small[i..i + 4]);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cpu_renderer_gives_what_cpu_render_gives() {
        let chain = Chain::parse("neon_grid|crt").unwrap();
        let pal = ShaderPalette::cyberpunk();
        let mut r = Renderer::cpu();
        assert!(!r.uses_gpu());
        let want = cpu::render(&chain, 40, 24, 0.7, 1.0, &pal);
        assert_eq!(r.render(&chain, 40, 24, 0.7, 1.0, &pal), &want[..]);
        // a size of nothing is one pixel
        assert_eq!(r.render(&chain, 0, 0, 0.0, 1.0, &pal).len(), 4);
    }

    #[test]
    fn a_picture_past_the_cpu_limit_is_rendered_smaller_and_scaled_to_size() {
        let chain = Chain::parse("bars").unwrap();
        let pal = ShaderPalette::cyberpunk();
        let (w, h) = (1280u32, 720u32);
        assert!(w * h > CPU_MAX_PIXELS);
        let big = render_cpu(&chain, w, h, 0.0, 1.0, &pal);
        assert_eq!(big.len(), (w * h * 4) as usize);
        // bars do not depend on the size: the scaled picture has the colour of the direct one,
        // in the middle of each bar
        let direct = cpu::render(&chain, w, h, 0.0, 1.0, &pal);
        for bar in 0..4u32 {
            let i = ((h / 2 * w + bar * w / 4 + w / 8) * 4) as usize;
            assert_eq!(big[i..i + 4], direct[i..i + 4], "bar {bar}");
        }
    }
}
