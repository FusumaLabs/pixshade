//! Argument types shared by the commands.

use pixshade::ShaderPalette;

/// A size like `640x360`.
#[derive(Clone, Copy, Debug)]
pub struct Size(pub u32, pub u32);

impl std::str::FromStr for Size {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, String> {
        let (w, h) = s
            .split_once(['x', 'X'])
            .ok_or("a size is WxH, like 640x360")?;
        let n = |v: &str| {
            v.trim()
                .parse::<u32>()
                .ok()
                .filter(|n| *n > 0)
                .ok_or(format!("`{v}` is not a size"))
        };
        Ok(Self(n(w)?, n(h)?))
    }
}

/// A palette constructor.
type Make = fn() -> ShaderPalette;

/// The palettes by name.
pub const PALETTES: [(&str, Make); 11] = [
    ("cyberpunk", ShaderPalette::cyberpunk),
    ("ghibli", ShaderPalette::ghibli),
    ("material3", ShaderPalette::material3),
    ("matrix", ShaderPalette::matrix),
    ("amber", ShaderPalette::amber),
    ("hyperspace", ShaderPalette::hyperspace),
    ("bladerunner", ShaderPalette::bladerunner),
    ("c64", ShaderPalette::c64),
    ("dos", ShaderPalette::dos),
    ("platformer", ShaderPalette::platformer),
    ("metroidvania", ShaderPalette::metroidvania),
];

/// The palette called `name`.
pub fn palette(name: &str) -> Result<ShaderPalette, String> {
    PALETTES
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, f)| f())
        .ok_or_else(|| {
            let names: Vec<&str> = PALETTES.iter().map(|(n, _)| *n).collect();
            format!("no palette `{name}`; there are {}", names.join(", "))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_size_is_width_x_height() {
        let Size(w, h) = "640x360".parse().expect("size");
        assert_eq!((w, h), (640, 360));
        assert!("640".parse::<Size>().is_err());
        assert!("0x10".parse::<Size>().is_err());
        assert!("axb".parse::<Size>().is_err());
    }

    #[test]
    fn every_palette_resolves_and_a_wrong_name_lists_them() {
        for (n, _) in PALETTES {
            assert!(palette(n).is_ok(), "{n}");
        }
        let e = palette("nope").expect_err("unknown");
        assert!(e.contains("cyberpunk") && e.contains("metroidvania"), "{e}");
    }
}
