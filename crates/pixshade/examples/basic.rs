//! Renders a chain on the CPU and writes it as a PPM picture: `cargo run --example basic [chain] [out.ppm]`.

use pixshade::{Chain, ShaderPalette, cpu};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let chain = Chain::parse(
        &args
            .next()
            .unwrap_or_else(|| "neon_grid|crt|vignette".into()),
    )?;
    let out = args.next().unwrap_or_else(|| "pixshade.ppm".into());
    let (w, h) = (640, 360);
    let bgra = cpu::render(&chain, w, h, 1.5, 1.0, &ShaderPalette::cyberpunk());
    let mut ppm = format!("P6\n{w} {h}\n255\n").into_bytes();
    ppm.extend(bgra.chunks(4).flat_map(|p| [p[2], p[1], p[0]]));
    std::fs::write(&out, ppm)?;
    println!("{} -> {out}", chain.text());
    Ok(())
}
