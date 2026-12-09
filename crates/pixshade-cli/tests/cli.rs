//! The `pixshade` binary end to end: arguments in, files and text out.

use std::path::PathBuf;
use std::process::{Command, Output};

fn pixshade(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_pixshade"))
        .args(args)
        .env("PIXSHADE_GPU", "0")
        .output()
        .expect("run pixshade")
}

fn text(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("pixshade-cli-it-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&d).expect("dir");
    d
}

fn png_size(path: &std::path::Path) -> (u32, u32) {
    let b = std::fs::read(path).expect("read png");
    assert_eq!(&b[..8], b"\x89PNG\r\n\x1a\n", "not a PNG");
    let n = |i: usize| u32::from_be_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
    (n(16), n(20))
}

#[test]
fn list_ids_prints_one_known_id_per_line() {
    let o = pixshade(&["list", "--ids"]);
    assert!(o.status.success());
    let t = text(&o);
    assert!(t.lines().count() > 200);
    assert!(t.lines().any(|l| l == "matrix_flight"));
    assert!(t.lines().all(|l| !l.contains(' ')));
}

#[test]
fn list_filters_by_family_and_kind() {
    let o = pixshade(&["list", "--ids", "-f", "legend", "-k", "post"]);
    assert!(o.status.success());
    let all = text(&pixshade(&["list", "--ids"]));
    let some = text(&o);
    assert!(!some.is_empty() && some.lines().count() < all.lines().count());
}

#[test]
fn list_json_is_an_array_of_objects() {
    let t = text(&pixshade(&["list", "--json", "-f", "legend"]));
    assert!(t.starts_with('[') && t.trim_end().ends_with(']'));
    assert!(t.contains("\"id\":\"") && t.contains("\"family\":"));
}

#[test]
fn list_presets_shows_chains() {
    let o = pixshade(&["list", "--presets"]);
    assert!(o.status.success() && text(&o).contains('|'));
}

#[test]
fn render_writes_a_png_of_the_asked_size() {
    let d = dir("render");
    let f = d.join("a.png");
    let o = pixshade(&[
        "render",
        "neon_grid|crt",
        "-o",
        f.to_str().unwrap(),
        "-s",
        "96x54",
    ]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    assert_eq!(png_size(&f), (96, 54));
}

#[test]
fn render_is_deterministic() {
    let d = dir("det");
    let (a, b) = (d.join("a.ppm"), d.join("b.ppm"));
    for f in [&a, &b] {
        assert!(
            pixshade(&[
                "render",
                "matrix_flight",
                "-o",
                f.to_str().unwrap(),
                "-s",
                "64x36",
                "-t",
                "2"
            ])
            .status
            .success()
        );
    }
    assert_eq!(std::fs::read(a).unwrap(), std::fs::read(b).unwrap());
}

#[test]
fn render_time_changes_the_picture() {
    let d = dir("time");
    let (a, b) = (d.join("a.ppm"), d.join("b.ppm"));
    for (f, t) in [(&a, "0"), (&b, "3")] {
        assert!(
            pixshade(&[
                "render",
                "neon_grid",
                "-o",
                f.to_str().unwrap(),
                "-s",
                "64x36",
                "-t",
                t
            ])
            .status
            .success()
        );
    }
    assert_ne!(std::fs::read(a).unwrap(), std::fs::read(b).unwrap());
}

#[test]
fn an_unknown_shader_fails_with_a_message() {
    let o = pixshade(&[
        "render",
        "no_such_shader",
        "-o",
        dir("bad").join("x.png").to_str().unwrap(),
    ]);
    assert!(!o.status.success());
    assert!(String::from_utf8_lossy(&o.stderr).starts_with("pixshade: "));
}

#[test]
fn an_unknown_palette_lists_the_known_ones() {
    let o = pixshade(&[
        "render",
        "neon_grid",
        "-p",
        "nope",
        "-o",
        dir("pal").join("x.png").to_str().unwrap(),
    ]);
    assert!(!o.status.success());
    assert!(String::from_utf8_lossy(&o.stderr).contains("cyberpunk"));
}

#[test]
fn sheet_tiles_the_chains() {
    let d = dir("sheet");
    let f = d.join("s.png");
    let o = pixshade(&[
        "sheet",
        "neon_grid",
        "matrix_flight",
        "jedi_battle",
        "-c",
        "2",
        "-s",
        "40x30",
        "-o",
        f.to_str().unwrap(),
    ]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    assert_eq!(png_size(&f), (80, 60));
}

#[test]
fn frames_writes_a_numbered_sequence() {
    let d = dir("frames");
    let o = pixshade(&[
        "frames",
        "neon_grid",
        "-n",
        "3",
        "-s",
        "32x18",
        "-o",
        d.to_str().unwrap(),
    ]);
    assert!(o.status.success());
    for i in 0..3 {
        assert!(d.join(format!("frame_{i:04}.png")).exists());
    }
}

#[test]
fn bench_prints_a_row_per_chain() {
    let o = pixshade(&[
        "bench",
        "neon_grid",
        "jedi_battle",
        "--runs",
        "1",
        "-s",
        "32x18",
    ]);
    assert!(o.status.success());
    let t = text(&o);
    assert!(t.contains("neon_grid") && t.contains("jedi_battle"));
}

#[test]
fn radiance_lights_the_built_in_room() {
    let d = dir("rad");
    let f = d.join("r.png");
    let o = pixshade(&["radiance", "--size", "64", "-o", f.to_str().unwrap()]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    assert_eq!(png_size(&f), (64, 64));
}

#[test]
fn radiance_reads_a_painted_scene() {
    let d = dir("radscene");
    let scene = d.join("scene.png");
    let out = d.join("lit.png");
    // a 32x32 room: a white light on the left, a wall in the middle
    let mut px = vec![128u8; 32 * 32 * 3];
    for y in 0..32 {
        px[(y * 32 + 4) * 3..(y * 32 + 4) * 3 + 3].fill(255);
        px[(y * 32 + 16) * 3..(y * 32 + 16) * 3 + 3].fill(0);
    }
    let mut enc = png::Encoder::new(std::fs::File::create(&scene).unwrap(), 32, 32);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().unwrap().write_image_data(&px).unwrap();
    let o = pixshade(&[
        "radiance",
        scene.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--bilinear",
    ]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    assert_eq!(png_size(&out), (32, 32));
}

#[test]
fn palettes_and_gpu_answer() {
    assert!(text(&pixshade(&["palettes"])).contains("matrix"));
    let g = text(&pixshade(&["gpu"]));
    assert!(g.contains("CPU") && g.contains("275"), "{g}");
}
