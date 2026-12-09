//! The shaders on the CPU: the same functions the GPU kernels are built from, one pixel at a
//! time, spread over all cores. Output matches the GPU to within a few levels of 255
//! (floating-point differences, which only show on hard edges).

use crate::frame::Frame;
use crate::math::{Vec3, vec2};
use crate::{Chain, Ctx, Func, ShaderPalette};

/// Renders `chain` and returns tightly packed **BGRA8**, `w * h * 4` bytes. `time` is seconds,
/// `intensity` (0..=1) how strongly post effects act.
pub fn render(
    chain: &Chain,
    w: u32,
    h: u32,
    time: f32,
    intensity: f32,
    pal: &ShaderPalette,
) -> Vec<u8> {
    let cur = render_float(chain, w, h, time, intensity, pal);
    let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    cur.iter()
        .flat_map(|c| [q(c.z), q(c.y), q(c.x), 255])
        .collect()
}

/// Like [`render`], with the colours as floats (`w * h`, row by row).
pub fn render_float(
    chain: &Chain,
    w: u32,
    h: u32,
    time: f32,
    intensity: f32,
    pal: &ShaderPalette,
) -> Vec<Vec3> {
    let (w, h) = (w.max(1), h.max(1));
    let ctx = Ctx::new(w, h, time, *pal).intensity(intensity);
    let mut cur: Vec<Vec3> = Vec::new();
    for info in chain.shaders() {
        let mut next = vec![Vec3::default(); (w * h) as usize];
        let prev = Frame::new(w, h, &cur);
        pass(&mut next, w, |uv| match info.func {
            Func::Gen(f) => f(uv, &ctx),
            Func::Post(f) => f(&prev, uv, &ctx),
        });
        cur = next;
    }
    cur
}

fn pass(out: &mut [Vec3], w: u32, f: impl Fn(crate::Vec2) -> Vec3 + Sync) {
    let h = out.len() as u32 / w;
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    if threads == 1 {
        // One core (a browser's wasm has no threads at all): run here, spawn nothing.
        for (n, px) in out.iter_mut().enumerate() {
            let (x, y) = ((n as u32 % w) as f32, (n as u32 / w) as f32);
            *px = f(vec2((x + 0.5) / w as f32, (y + 0.5) / h as f32));
        }
        return;
    }
    let band = (h as usize).div_ceil(threads).max(1) * w as usize;
    std::thread::scope(|s| {
        for (bi, chunk) in out.chunks_mut(band).enumerate() {
            let f = &f;
            s.spawn(move || {
                for (i, px) in chunk.iter_mut().enumerate() {
                    let n = (bi * band + i) as u32;
                    let (x, y) = ((n % w) as f32, (n / w) as f32);
                    *px = f(vec2((x + 0.5) / w as f32, (y + 0.5) / h as f32));
                }
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pixel(buf: &[u8], w: u32, x: u32, y: u32) -> [u8; 4] {
        let i = ((y * w + x) * 4) as usize;
        [buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]
    }

    /// Every generator alone, and every post effect after the source of its family, in the
    /// palette of the family: finite colours, opaque pixels, at two times.
    #[test]
    fn every_shader_renders_finite_opaque_pixels() {
        for s in crate::catalog() {
            let pal = s.family.palette();
            let chain = if s.is_generator() {
                Chain::new(&[s.id])
            } else {
                Chain::new(&[s.family.default_source(), s.id])
            }
            .unwrap();
            for time in [0.0, 7.25] {
                let f = render_float(&chain, 24, 16, time, 1.0, &pal);
                for c in &f {
                    assert!(
                        c.x.is_finite() && c.y.is_finite() && c.z.is_finite(),
                        "{} at {time}",
                        chain.text()
                    );
                }
                let b = render(&chain, 24, 16, time, 1.0, &pal);
                assert_eq!(b.len(), 24 * 16 * 4);
                assert!(b.chunks(4).all(|p| p[3] == 255));
            }
        }
    }

    #[test]
    fn bars_are_the_palette_in_bgra() {
        let pal = ShaderPalette::new(
            [0, 0, 0],
            [250, 250, 250],
            [200, 10, 20],
            [10, 200, 30],
            [20, 30, 200],
        );
        let b = render(&Chain::parse("bars").unwrap(), 40, 4, 0.0, 1.0, &pal);
        assert_eq!(
            pixel(&b, 40, 4, 1),
            [20, 10, 200, 255],
            "the first bar is `a`, as B G R A"
        );
        assert_eq!(pixel(&b, 40, 14, 1), [30, 200, 10, 255], "then `b`");
        assert_eq!(pixel(&b, 40, 24, 1), [200, 30, 20, 255], "then `c`");
        assert_eq!(
            pixel(&b, 40, 34, 1),
            [250, 250, 250, 255],
            "then the foreground"
        );
    }

    #[test]
    fn time_moves_a_shader_and_the_same_time_repeats_it() {
        let pal = ShaderPalette::cyberpunk();
        let c = Chain::parse("plasma").unwrap();
        let a = render(&c, 32, 20, 0.0, 1.0, &pal);
        assert_eq!(a, render(&c, 32, 20, 0.0, 1.0, &pal));
        assert_ne!(a, render(&c, 32, 20, 2.0, 1.0, &pal));
    }

    #[test]
    fn intensity_zero_leaves_the_picture_alone() {
        let pal = ShaderPalette::cyberpunk();
        let base = render(&Chain::parse("plasma").unwrap(), 32, 20, 1.0, 1.0, &pal);
        for fx in ["vignette", "negative"] {
            let with = render(
                &Chain::parse(&format!("plasma|{fx}")).unwrap(),
                32,
                20,
                1.0,
                0.0,
                &pal,
            );
            let off = render(&Chain::parse("plasma").unwrap(), 32, 20, 1.0, 0.0, &pal);
            let _ = &base;
            let diff = with
                .iter()
                .zip(&off)
                .map(|(a, b)| a.abs_diff(*b) as u32)
                .max()
                .unwrap();
            assert!(diff <= 1, "{fx}: {diff}");
        }
    }

    #[test]
    fn negative_inverts_and_a_vignette_darkens_the_corners_only() {
        let pal = ShaderPalette::new(
            [0, 0, 0],
            [255, 255, 255],
            [200, 10, 20],
            [0, 0, 0],
            [0, 0, 0],
        );
        let plain = render(&Chain::parse("bars").unwrap(), 40, 40, 0.0, 1.0, &pal);
        let neg = render(
            &Chain::parse("bars|negative").unwrap(),
            40,
            40,
            0.0,
            1.0,
            &pal,
        );
        let (p, n) = (pixel(&plain, 40, 2, 20), pixel(&neg, 40, 2, 20));
        assert_eq!([255 - p[0], 255 - p[1], 255 - p[2]], [n[0], n[1], n[2]]);
        let vig = render(
            &Chain::parse("bars|vignette").unwrap(),
            40,
            40,
            0.0,
            1.0,
            &pal,
        );
        let sum = |p: [u8; 4]| u32::from(p[0]) + u32::from(p[1]) + u32::from(p[2]);
        assert!(
            sum(pixel(&vig, 40, 0, 0)) < sum(pixel(&plain, 40, 0, 0)) / 2,
            "the corner is dark"
        );
        assert_eq!(
            sum(pixel(&vig, 40, 20, 20)),
            sum(pixel(&plain, 40, 20, 20)),
            "the middle is not touched"
        );
    }
}
