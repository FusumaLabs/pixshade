//! The `pixshade` command line.

mod args;
mod list;
mod png_io;
mod radiance;
mod render;

use std::path::PathBuf;
use std::process::{Command, ExitCode};

use args::{PALETTES, Size};
use clap::{Args, Parser, Subcommand};
use pixshade::{Kind, Renderer, catalog};

/// Pixel shaders in Rust: list, render, light, benchmark.
#[derive(Parser)]
#[command(version, about, propagate_version = true)]
struct Cli {
    #[command(subcommand)]
    command: Cmd,
}

/// How a picture is made.
#[derive(Args)]
struct LookArgs {
    /// Size, WxH.
    #[arg(long, short, default_value = "640x360")]
    size: Size,
    /// Time in seconds.
    #[arg(long, short, default_value_t = 1.5)]
    time: f32,
    /// Effect strength.
    #[arg(long, short, default_value_t = 1.0)]
    intensity: f32,
    /// Palette name (see `pixshade palettes`); the family's own by default.
    #[arg(long, short)]
    palette: Option<String>,
    /// Render on the CPU, at any size.
    #[arg(long)]
    cpu: bool,
}

impl From<LookArgs> for render::Look {
    fn from(a: LookArgs) -> Self {
        Self {
            size: a.size,
            time: a.time,
            intensity: a.intensity,
            palette: a.palette,
            cpu: a.cpu,
        }
    }
}

#[derive(Clone, Copy, clap::ValueEnum)]
enum KindArg {
    Gen,
    Post,
}

#[derive(Subcommand)]
enum Cmd {
    /// List the shaders (or the presets).
    List {
        /// Part of a family name, like `legend` or `matrix`.
        #[arg(long, short)]
        family: Option<String>,
        /// Only generators or only post effects.
        #[arg(long, short)]
        kind: Option<KindArg>,
        /// Part of a gallery group name.
        #[arg(long, short)]
        group: Option<String>,
        /// One id per line, for scripts.
        #[arg(long, conflicts_with_all = ["json", "presets"])]
        ids: bool,
        /// A JSON array.
        #[arg(long, conflicts_with = "presets")]
        json: bool,
        /// The ready-made chains instead.
        #[arg(long)]
        presets: bool,
    },
    /// Render a chain (like `neon_grid|crt`) to a PNG (or `.ppm`).
    Render {
        /// The chain: a generator, then post effects, joined by `|`.
        chain: String,
        /// The file to write.
        #[arg(long, short, default_value = "pixshade.png")]
        out: PathBuf,
        #[command(flatten)]
        look: LookArgs,
    },
    /// Render several chains side by side in a contact sheet.
    Sheet {
        /// The chains.
        #[arg(required = true)]
        chains: Vec<String>,
        /// The file to write.
        #[arg(long, short, default_value = "sheet.png")]
        out: PathBuf,
        /// Columns.
        #[arg(long, short, default_value_t = 3)]
        cols: usize,
        #[command(flatten)]
        look: LookArgs,
    },
    /// Render a numbered PNG sequence, for a video or a GIF.
    Frames {
        /// The chain.
        chain: String,
        /// The directory (made if missing).
        #[arg(long, short, default_value = "frames")]
        out: PathBuf,
        /// How many frames.
        #[arg(long, short = 'n', default_value_t = 60)]
        count: u32,
        /// Frames per second of the animation.
        #[arg(long, default_value_t = 30.0)]
        fps: f32,
        #[command(flatten)]
        look: LookArgs,
    },
    /// Time chains on the CPU and on the automatic renderer.
    Bench {
        /// The chains.
        #[arg(required = true)]
        chains: Vec<String>,
        /// Runs per chain (the best counts).
        #[arg(long, default_value_t = 10)]
        runs: u32,
        #[command(flatten)]
        look: LookArgs,
    },
    /// Light a scene with radiance cascades: the built-in room, or a painted PNG.
    Radiance {
        /// A scene picture: black is a wall, a bright pixel a light of its colour. The built-in room without it.
        scene: Option<PathBuf>,
        /// Size of the built-in room (pixels, square).
        #[arg(long, default_value_t = 256)]
        size: u32,
        /// The file to write.
        #[arg(long, short, default_value = "radiance.png")]
        out: PathBuf,
        /// Probe spacing of cascade 0.
        #[arg(long, default_value_t = 1)]
        spacing: u32,
        /// Directions per probe in cascade 0.
        #[arg(long, default_value_t = 4)]
        directions: u32,
        /// The paper's bilinear fix: no leaks through thin walls, about 4x the time.
        #[arg(long)]
        bilinear: bool,
        /// Brightness of the picture.
        #[arg(long, default_value_t = 1.0)]
        exposure: f32,
        /// Sky light from beyond the edge.
        #[arg(long, default_value_t = 0.0)]
        ambient: f32,
        /// Solve on one CPU thread.
        #[arg(long)]
        cpu: bool,
        /// Time the solve: runs to measure.
        #[arg(long, default_value_t = 0)]
        bench: u32,
    },
    /// The palettes by name.
    Palettes,
    /// Is there a GPU these commands will use?
    Gpu,
    /// Translate AGSL to Rust (runs `agsl2rs`, which must be installed).
    #[command(disable_help_flag = true)]
    Agsl {
        /// Arguments for `agsl2rs`.
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
}

fn kind(k: Option<KindArg>) -> Option<Kind> {
    k.map(|k| match k {
        KindArg::Gen => Kind::Generator,
        KindArg::Post => Kind::Post,
    })
}

fn run(cli: Cli) -> Result<(), Box<dyn std::error::Error>> {
    match cli.command {
        Cmd::List {
            family,
            kind: k,
            group,
            ids,
            json,
            presets,
        } => {
            if presets {
                list::print_presets();
                return Ok(());
            }
            let shaders = list::select(&list::Filter {
                family,
                kind: kind(k),
                group,
            });
            match (ids, json) {
                (true, _) => list::print_ids(&shaders),
                (_, true) => list::print_json(&shaders),
                _ => list::print_table(&shaders),
            }
            Ok(())
        }
        Cmd::Render { chain, out, look } => render::render(&chain, &out, &look.into()),
        Cmd::Sheet {
            chains,
            out,
            cols,
            look,
        } => render::sheet(&chains, &out, cols, &look.into()),
        Cmd::Frames {
            chain,
            out,
            count,
            fps,
            look,
        } => render::frames(&chain, &out, count, fps, &look.into()),
        Cmd::Bench { chains, runs, look } => render::bench(&chains, runs, &look.into()),
        Cmd::Radiance {
            scene,
            size,
            out,
            spacing,
            directions,
            bilinear,
            exposure,
            ambient,
            cpu,
            bench,
        } => {
            let scene = match scene {
                Some(p) => radiance::from_png(&p)?,
                None => radiance::demo(size),
            };
            let set = radiance::Settings {
                spacing,
                directions,
                bilinear,
                exposure,
                ambient,
                cpu,
            };
            radiance::run(&scene, &set, &out, bench)
        }
        Cmd::Palettes => {
            for (n, _) in PALETTES {
                println!("{n}");
            }
            Ok(())
        }
        Cmd::Gpu => {
            let r = Renderer::new();
            println!(
                "shader chains: {}",
                if r.uses_gpu() {
                    "GPU"
                } else {
                    "CPU (no adapter, or built without the `gpu` feature)"
                }
            );
            let mut solver = pixshade::radiance::Solver::new();
            let (scene, c) = (radiance::demo(256), pixshade::radiance::Cascades::default());
            for _ in 0..2 {
                solver.solve(&scene, &c);
            }
            let words = if solver.uses_gpu() {
                "GPU (from 96x96 pixels)"
            } else {
                "CPU"
            };
            println!("radiance:      {words}");
            println!("{} shaders in the catalogue", catalog().len());
            Ok(())
        }
        Cmd::Agsl { args } => {
            let status = Command::new("agsl2rs").args(&args).status().map_err(|e| {
                format!("could not run `agsl2rs` ({e}); install it from https://github.com/FusumaLabs/agsl2rs with `cargo install --git ... agsl2rs`")
            })?;
            if status.success() {
                Ok(())
            } else {
                Err(format!("agsl2rs exited with {status}").into())
            }
        }
    }
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("pixshade: {e}");
            ExitCode::FAILURE
        }
    }
}
