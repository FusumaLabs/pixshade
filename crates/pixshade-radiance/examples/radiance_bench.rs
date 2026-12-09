//! Times `radiance::solve` by scene size and layout, and measures how far each is from the brute-force `reference`.
use pixshade_radiance::vec3;
use pixshade_radiance::{Cascades, Cell, Merge, Scene, Solver, reference};
use std::time::Instant;

fn scene(n: u32) -> Scene {
    let f = n as f32;
    let mut s = Scene::new(n, n);
    s.fill_rect(f * 0.4, f * 0.22, f * 0.46, f * 0.58, Cell::wall());
    s.fill_rect(f * 0.62, f * 0.5, f * 0.82, f * 0.58, Cell::wall());
    s.fill_disc(f * 0.2, f * 0.5, f * 0.05, Cell::light(vec3(8.0, 5.0, 2.0)));
    s
}

/// `gpu` as the first argument: the solver that picks the GPU (every size), else a CPU solver on that many threads (default 1).
fn solver() -> Solver {
    match std::env::args().nth(1).as_deref() {
        Some("gpu") => Solver::new().gpu_from(0),
        Some(n) => Solver::with_threads(n.parse().unwrap_or(1)),
        None => Solver::with_threads(1),
    }
}

fn main() {
    let layouts = [
        ("default (spacing 1, 4 dirs)", Cascades::default()),
        (
            "spacing 2",
            Cascades {
                spacing: 2,
                ..Cascades::default()
            },
        ),
        (
            "spacing 2, 8 dirs",
            Cascades {
                spacing: 2,
                directions: 8,
                ..Cascades::default()
            },
        ),
        (
            "merge: Bilinear",
            Cascades {
                merge: Merge::Bilinear,
                ..Cascades::default()
            },
        ),
        (
            "spacing: 2, merge: Bilinear",
            Cascades {
                spacing: 2,
                merge: Merge::Bilinear,
                ..Cascades::default()
            },
        ),
    ];
    println!(
        "{:<30}{:>6}{:>10}{:>12}",
        "layout", "size", "ms", "err vs ref"
    );
    for n in [48u32, 96, 192, 384, 768] {
        let sc = scene(n);
        let truth = if n <= 96 {
            Some(reference(&sc, 512))
        } else {
            None
        };
        for (name, c) in &layouts {
            // a kept solver, as a UI would have, and the best of a few runs
            let mut solver = solver();
            let mut ms = f64::MAX;
            for _ in 0..10 {
                let t = Instant::now();
                solver.solve(&sc, c);
                ms = ms.min(t.elapsed().as_secs_f64() * 1e3);
            }
            let light = solver.solve(&sc, c);
            let err = truth.as_ref().map(|r| {
                let (mut num, mut den) = (0.0f32, 0.0f32);
                for (a, b) in light.iter().zip(r) {
                    num += (a.x - b.x).abs();
                    den += b.x.abs();
                }
                num / den.max(1e-6)
            });
            println!(
                "{name:<30}{n:>6}{ms:>10.2}{:>12}",
                err.map_or("-".into(), |e| format!("{:.1}%", e * 100.0))
            );
        }
    }
}
