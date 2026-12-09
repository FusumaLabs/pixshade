//! A contact sheet of chains on the CPU, as a PPM: `cargo run --release --example sheet -- out.ppm COLS W H TIME chain...`.

use pixshade::{Chain, ShaderPalette, cpu};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let out = &a[0];
    let cols: usize = a[1].parse()?;
    let (w, h): (usize, usize) = (a[2].parse()?, a[3].parse()?);
    let time: f32 = a[4].parse()?;
    let chains = &a[5..];
    let rows = chains.len().div_ceil(cols);
    let mut rgb = vec![0u8; cols * w * rows * h * 3];
    for (i, text) in chains.iter().enumerate() {
        let chain = Chain::parse(text)?;
        let bgra = cpu::render(
            &chain,
            w as u32,
            h as u32,
            time,
            1.0,
            &ShaderPalette::cyberpunk(),
        );
        let (cx, cy) = (i % cols * w, i / cols * h);
        for y in 0..h {
            for x in 0..w {
                let p = &bgra[(y * w + x) * 4..];
                let o = ((cy + y) * cols * w + cx + x) * 3;
                rgb[o..o + 3].copy_from_slice(&[p[2], p[1], p[0]]);
            }
        }
    }
    let mut ppm = format!("P6\n{} {}\n255\n", cols * w, rows * h).into_bytes();
    ppm.extend(rgb);
    std::fs::write(out, ppm)?;
    Ok(())
}
