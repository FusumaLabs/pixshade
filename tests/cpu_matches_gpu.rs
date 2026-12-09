//! The point of the crate: every shader (generators, and post effects after their family's
//! source) renders on the CPU to nearly the same picture as on the GPU. Skipped without a real
//! adapter.
#![cfg(feature = "gpu")]

use pixshade::{Chain, catalog, cpu, gpu::Gpu};

/// (mean absolute difference per channel in levels, share of channels off by more than 24).
fn diff(a: &[u8], b: &[u8]) -> (f64, f64) {
    let (mut sum, mut big) = (0u64, 0usize);
    for (x, y) in a.iter().zip(b) {
        let d = x.abs_diff(*y);
        sum += u64::from(d);
        big += usize::from(d > 24);
    }
    (sum as f64 / a.len() as f64, big as f64 / a.len() as f64)
}

/// Shaders whose picture hangs on floored floats (random plates, columns of code): GPU and CPU round differently.
const CHAOTIC: [&str; 2] = ["matrix_flight", "turbo_screen"];

#[test]
fn cpu_and_gpu_render_the_same_picture() {
    let Some(mut gpu) = Gpu::new() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let (w, h) = (96, 54);
    let mut worst = (String::new(), 0.0f64);
    let mut bad = Vec::new();
    for info in catalog() {
        let pal = info.family.palette();
        let chain = if info.is_generator() {
            Chain::new(&[info.id])
        } else {
            Chain::new(&[info.family.default_source(), info.id])
        }
        .unwrap();
        let g = gpu.render(&chain, w, h, 1.3, 1.0, &pal).unwrap().to_vec();
        let c = cpu::render(&chain, w, h, 1.3, 1.0, &pal);
        assert_eq!(g.len(), c.len());
        let (mean, big) = diff(&g, &c);
        if mean > worst.1 {
            worst = (info.id.to_string(), mean);
        }
        // Hard edges and chaotic shaders may differ in a few pixels, never in most. A few hash every pixel by a floored
        // float, so one rounding step on the other side of an integer sends that cell a different way: they get more.
        let (max_mean, max_big) = if CHAOTIC.contains(&info.id) {
            (12.0, 0.2)
        } else {
            (6.0, 0.08)
        };
        if mean > max_mean || big > max_big {
            bad.push(format!(
                "{} (mean {mean:.2}, off {:.1}%)",
                info.id,
                big * 100.0
            ));
        }
    }
    eprintln!("worst mean difference: {} {:.3}", worst.0, worst.1);
    assert!(bad.is_empty(), "CPU and GPU disagree: {bad:#?}");
}
