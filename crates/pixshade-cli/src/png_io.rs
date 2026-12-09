//! Reading and writing pictures: PNG for everything, PPM when the name ends in `.ppm`.

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

/// An RGB picture, 3 bytes per pixel, row by row.
pub struct Rgb {
    /// Width in pixels.
    pub w: u32,
    /// Height in pixels.
    pub h: u32,
    /// `w * h * 3` bytes.
    pub data: Vec<u8>,
}

impl Rgb {
    /// From packed BGRA, as the renderers give it.
    pub fn from_bgra(w: u32, h: u32, bgra: &[u8]) -> Self {
        let data = bgra
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|p| [p[2], p[1], p[0]])
            .collect();
        Self { w, h, data }
    }
}

/// Write `img` to `path`: PPM for `.ppm`, else PNG.
pub fn save(path: &Path, img: &Rgb) -> Result<(), Box<dyn std::error::Error>> {
    let out = BufWriter::new(File::create(path)?);
    if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("ppm"))
    {
        let mut out = out;
        write!(out, "P6\n{} {}\n255\n", img.w, img.h)?;
        out.write_all(&img.data)?;
        return Ok(out.flush()?);
    }
    let mut enc = png::Encoder::new(out, img.w, img.h);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()?.write_image_data(&img.data)?;
    Ok(())
}

/// Read a PNG as RGB (alpha dropped, 16-bit and palette pictures converted).
pub fn load(path: &Path) -> Result<Rgb, Box<dyn std::error::Error>> {
    let mut dec = png::Decoder::new(std::io::BufReader::new(File::open(path)?));
    dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = dec.read_info()?;
    let mut buf = vec![0; reader.output_buffer_size().ok_or("picture too large")?];
    let info = reader.next_frame(&mut buf)?;
    let px = &buf[..info.buffer_size()];
    let data = match info.color_type {
        png::ColorType::Rgb => px.to_vec(),
        png::ColorType::Rgba => px
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[1], p[2]])
            .collect(),
        png::ColorType::Grayscale => px.iter().flat_map(|&g| [g, g, g]).collect(),
        png::ColorType::GrayscaleAlpha => px
            .as_chunks::<2>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[0], p[0]])
            .collect(),
        png::ColorType::Indexed => return Err("an indexed PNG was not expanded".into()),
    };
    Ok(Rgb {
        w: info.width,
        h: info.height,
        data,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bgra_becomes_rgb() {
        let img = Rgb::from_bgra(2, 1, &[1, 2, 3, 255, 4, 5, 6, 255]);
        assert_eq!(img.data, [3, 2, 1, 6, 5, 4]);
    }

    #[test]
    fn a_png_round_trips_and_a_ppm_has_its_header() {
        let dir = std::env::temp_dir().join(format!("pixshade-cli-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("dir");
        let img = Rgb {
            w: 2,
            h: 2,
            data: (0..12).collect(),
        };
        let png = dir.join("a.png");
        save(&png, &img).expect("save png");
        let back = load(&png).expect("load png");
        assert_eq!((back.w, back.h, back.data), (2, 2, img.data.clone()));
        let ppm = dir.join("a.ppm");
        save(&ppm, &img).expect("save ppm");
        assert!(
            std::fs::read(&ppm)
                .expect("read")
                .starts_with(b"P6\n2 2\n255\n")
        );
        std::fs::remove_dir_all(dir).ok();
    }
}
