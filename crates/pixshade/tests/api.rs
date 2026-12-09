//! The public API as a user sees it: parse a chain, render, read pixels.

use pixshade::{Chain, ChainError, Kind, ShaderPalette, catalog, cpu};

#[test]
fn a_chain_renders_to_opaque_bgra() {
    let chain = Chain::parse("neon_grid|crt|vignette").unwrap();
    let px = cpu::render(&chain, 48, 30, 0.5, 1.0, &ShaderPalette::cyberpunk());
    assert_eq!(px.len(), 48 * 30 * 4);
    assert!(px.chunks(4).all(|p| p[3] == 255));
}

#[test]
fn the_catalogue_round_trips_through_the_text_form() {
    for g in catalog().iter().filter(|s| s.kind == Kind::Generator) {
        let text = format!("{}|vignette", g.id);
        assert_eq!(Chain::parse(&text).unwrap().text(), text);
    }
}

#[test]
fn a_bad_chain_says_why() {
    assert_eq!(
        Chain::parse("vignette").unwrap_err(),
        ChainError::Order("vignette".into())
    );
    assert!(
        Chain::parse("nope")
            .unwrap_err()
            .to_string()
            .contains("nope")
    );
}

#[test]
fn a_zero_sized_picture_is_one_pixel_not_a_panic() {
    let chain = Chain::parse("plasma").unwrap();
    assert_eq!(
        cpu::render(&chain, 0, 0, 0.0, 1.0, &ShaderPalette::cyberpunk()).len(),
        4
    );
}
