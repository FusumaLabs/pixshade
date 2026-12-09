//! `render`, `sheet`, `frames` and `bench`: running chains.

use std::path::{Path, PathBuf};
use std::time::Instant;

use pixshade::{Chain, Renderer, ShaderPalette, cpu};

use crate::args::{Size, palette};
use crate::png_io::{Rgb, save};

type Res<T> = Result<T, Box<dyn std::error::Error>>;

/// How a picture is made.
pub struct Look {
    /// Size in pixels.
    pub size: Size,
    /// Time in seconds.
    pub time: f32,
    /// Effect strength.
    pub intensity: f32,
    /// Palette name; the family's own when `None`.
    pub palette: Option<String>,
    /// Force the CPU (and no scaling past 640x360).
    pub cpu: bool,
}

impl Look {
    /// The palette of this look for `chain`.
    pub fn palette_for(&self, chain: &Chain) -> Result<ShaderPalette, String> {
        match &self.palette {
            Some(n) => palette(n),
            None => Ok(chain
                .shaders()
                .first()
                .map_or_else(ShaderPalette::cyberpunk, |s| s.family.palette())),
        }
    }
}

/// A renderer for this look.
pub fn renderer(look: &Look) -> Option<Renderer> {
    (!look.cpu).then(Renderer::new)
}

/// One picture of `chain`.
pub fn picture(r: &mut Option<Renderer>, chain: &Chain, look: &Look, time: f32) -> Res<Rgb> {
    let pal = look.palette_for(chain)?;
    let Size(w, h) = look.size;
    let bgra = match r {
        Some(r) => r.render(chain, w, h, time, look.intensity, &pal).to_vec(),
        None => cpu::render(chain, w, h, time, look.intensity, &pal),
    };
    Ok(Rgb::from_bgra(w, h, &bgra))
}

/// `render`: one chain to one file.
pub fn render(chain: &str, out: &Path, look: &Look) -> Res<()> {
    let chain = Chain::parse(chain)?;
    let mut r = renderer(look);
    save(out, &picture(&mut r, &chain, look, look.time)?)?;
    println!("{} -> {}", chain.text(), out.display());
    Ok(())
}

/// `sheet`: chains side by side in a grid.
pub fn sheet(chains: &[String], out: &Path, cols: usize, look: &Look) -> Res<()> {
    let Size(w, h) = look.size;
    let (w, h) = (w as usize, h as usize);
    let cols = cols.clamp(1, chains.len().max(1));
    let rows = chains.len().div_ceil(cols);
    let mut data = vec![0u8; cols * w * rows * h * 3];
    let mut r = renderer(look);
    for (i, text) in chains.iter().enumerate() {
        let chain = Chain::parse(text)?;
        let pic = picture(&mut r, &chain, look, look.time)?;
        let (cx, cy) = (i % cols * w, i / cols * h);
        for y in 0..h {
            let from = y * w * 3;
            let to = ((cy + y) * cols * w + cx) * 3;
            data[to..to + w * 3].copy_from_slice(&pic.data[from..from + w * 3]);
        }
    }
    save(
        out,
        &Rgb {
            w: (cols * w) as u32,
            h: (rows * h) as u32,
            data,
        },
    )?;
    println!("{} chains -> {}", chains.len(), out.display());
    Ok(())
}

/// `frames`: a numbered PNG sequence.
pub fn frames(chain: &str, dir: &Path, count: u32, fps: f32, look: &Look) -> Res<()> {
    let chain = Chain::parse(chain)?;
    std::fs::create_dir_all(dir)?;
    let mut r = renderer(look);
    for i in 0..count {
        let t = look.time + i as f32 / fps;
        let file: PathBuf = dir.join(format!("frame_{i:04}.png"));
        save(&file, &picture(&mut r, &chain, look, t)?)?;
    }
    println!("{count} frames of {} -> {}", chain.text(), dir.display());
    Ok(())
}

/// `bench`: milliseconds per picture on the CPU and on the automatic renderer.
pub fn bench(chains: &[String], runs: u32, look: &Look) -> Res<()> {
    let mut auto = Renderer::new();
    println!(
        "{:<34}{:>10}{:>10}   ({}x{}, best of {runs})",
        "chain",
        "cpu ms",
        if auto.uses_gpu() { "gpu ms" } else { "auto ms" },
        look.size.0,
        look.size.1
    );
    let Size(w, h) = look.size;
    for text in chains {
        let chain = Chain::parse(text)?;
        let pal = look.palette_for(&chain)?;
        let best = |mut f: Box<dyn FnMut()>| {
            f();
            (0..runs.max(1))
                .map(|_| {
                    let t = Instant::now();
                    f();
                    t.elapsed().as_secs_f64() * 1e3
                })
                .fold(f64::MAX, f64::min)
        };
        let c = best(Box::new(|| {
            std::hint::black_box(cpu::render(&chain, w, h, look.time, look.intensity, &pal));
        }));
        let a = best(Box::new(|| {
            std::hint::black_box(
                auto.render(&chain, w, h, look.time, look.intensity, &pal)
                    .len(),
            );
        }));
        println!("{:<34}{c:>10.2}{a:>10.2}", chain.text());
    }
    Ok(())
}
