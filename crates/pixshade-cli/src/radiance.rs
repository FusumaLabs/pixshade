//! `radiance`: light a scene with radiance cascades and write the picture.

use std::path::Path;
use std::time::Instant;

use pixshade::radiance::{Cascades, Cell, Merge, Scene, Solver, picture, vec3};

use crate::png_io::{Rgb, load, save};

type Res<T> = Result<T, Box<dyn std::error::Error>>;

/// The solver settings.
pub struct Settings {
    /// Probe spacing of cascade 0.
    pub spacing: u32,
    /// Directions per probe in cascade 0.
    pub directions: u32,
    /// The paper's bilinear fix.
    pub bilinear: bool,
    /// Brightness of the picture.
    pub exposure: f32,
    /// Sky light from beyond the edge.
    pub ambient: f32,
    /// Solve on one CPU thread.
    pub cpu: bool,
}

/// A room with two walls, a lamp and a warm lamp, `n` pixels square.
pub fn demo(n: u32) -> Scene {
    let f = n as f32;
    let mut s = Scene::new(n, n);
    s.fill_rect(f * 0.4, f * 0.22, f * 0.46, f * 0.58, Cell::wall());
    s.fill_rect(f * 0.62, f * 0.5, f * 0.82, f * 0.58, Cell::wall());
    s.fill_disc(f * 0.2, f * 0.5, f * 0.05, Cell::light(vec3(8.0, 5.0, 2.0)));
    s.fill_disc(
        f * 0.75,
        f * 0.25,
        f * 0.03,
        Cell::light(vec3(2.0, 5.0, 8.0)),
    );
    s
}

/// A scene painted as a picture: black is a wall, a bright pixel (any channel at 200 or more) a light of that colour,
/// anything else open space.
pub fn from_png(path: &Path) -> Res<Scene> {
    let img: Rgb = load(path)?;
    let mut s = Scene::new(img.w, img.h);
    for y in 0..img.h {
        for x in 0..img.w {
            let i = (y * img.w + x) as usize * 3;
            let p = &img.data[i..i + 3];
            let max = p.iter().copied().max().unwrap_or(0);
            if max == 0 {
                s.set(x, y, Cell::wall());
            } else if max >= 200 {
                let k = 8.0 / 255.0;
                s.set(
                    x,
                    y,
                    Cell::light(vec3(
                        f32::from(p[0]) * k,
                        f32::from(p[1]) * k,
                        f32::from(p[2]) * k,
                    )),
                );
            }
        }
    }
    Ok(s)
}

/// Solve `scene` and write the picture to `out`; with `runs > 0` also time the solve.
pub fn run(scene: &Scene, set: &Settings, out: &Path, runs: u32) -> Res<()> {
    let c = Cascades {
        spacing: set.spacing,
        directions: set.directions,
        merge: if set.bilinear {
            Merge::Bilinear
        } else {
            Merge::Plain
        },
        ambient: vec3(set.ambient, set.ambient, set.ambient),
        ..Cascades::default()
    };
    let mut solver = if set.cpu {
        Solver::with_threads(1)
    } else {
        Solver::new()
    };
    if runs > 0 {
        let ms = (0..runs).map(|_| {
            let t = Instant::now();
            solver.solve(scene, &c);
            t.elapsed().as_secs_f64() * 1e3
        });
        let best = ms.fold(f64::MAX, f64::min);
        println!(
            "{}x{} on the {}: {best:.2} ms (best of {runs})",
            scene.width(),
            scene.height(),
            if solver.uses_gpu() { "GPU" } else { "CPU" }
        );
    }
    let light = solver.solve(scene, &c).to_vec();
    let rgb = picture(scene, &light, set.exposure);
    save(
        out,
        &Rgb {
            w: scene.width(),
            h: scene.height(),
            data: rgb,
        },
    )?;
    println!("{}x{} -> {}", scene.width(), scene.height(), out.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_painted_scene_has_walls_lights_and_open_space() {
        let dir = std::env::temp_dir().join(format!("pixshade-cli-rad-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("dir");
        let file = dir.join("s.png");
        // wall, white light, grey open space
        save(
            &file,
            &Rgb {
                w: 3,
                h: 1,
                data: vec![0, 0, 0, 255, 255, 255, 90, 90, 90],
            },
        )
        .expect("save");
        let s = from_png(&file).expect("scene");
        assert_eq!(s.cell(0, 0), Cell::wall());
        assert_eq!(s.cell(1, 0), Cell::light(vec3(8.0, 8.0, 8.0)));
        assert_eq!(s.cell(2, 0), Cell::EMPTY);
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn the_demo_room_has_a_light() {
        let s = demo(64);
        assert!(
            (0..64)
                .any(|y| (0..64)
                    .any(|x| s.cell(x, y) != Cell::EMPTY && s.cell(x, y) != Cell::wall()))
        );
    }
}
