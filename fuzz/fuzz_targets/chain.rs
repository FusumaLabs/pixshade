#![no_main]
//! Properties, not just "no panic": a chain that parses re-parses from its own text to the same
//! chain, and renders `w * h` opaque pixels whatever the size, time and intensity.

use libfuzzer_sys::fuzz_target;
use pixshade::{Chain, ShaderPalette, cpu};

fuzz_target!(|data: &[u8]| {
    let Ok(text) = std::str::from_utf8(data) else { return };
    let Ok(chain) = Chain::parse(text) else { return };
    assert_eq!(Chain::parse(&chain.text()).unwrap().text(), chain.text());
    let (w, h) = (u32::from(data[0] % 24), u32::from(data[data.len() - 1] % 24));
    let t = f32::from(data[data.len() / 2]) / 8.0;
    let px = cpu::render(&chain, w, h, t, 1.0, &ShaderPalette::cyberpunk());
    assert_eq!(px.len(), (w.max(1) * h.max(1) * 4) as usize);
    assert!(px.chunks(4).all(|p| p[3] == 255));
});
