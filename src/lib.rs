//! # pixshade
//!
//! Per-pixel shaders written once in plain Rust. The same source runs on the CPU as ordinary
//! code ([`cpu::render`]) and is compiled by rust-gpu to WGSL for the GPU (`tools/kernels`).
//! The crate knows no UI toolkit and no design system: a host passes a five-colour
//! [`ShaderPalette`], a size and a time, and gets pixels back.
//!
//! * **Generators** make a picture from nothing (`plasma`, `neon_grid`, `digital_rain`).
//! * **Post effects** transform the picture before them (`crt`, `vhs`, `gameboy`).
//! * A **chain** is a generator and then post effects: `"neon_grid|crt|vignette"`.
//! * [`catalog`] lists every shader (about 200, in nine [`Family`]s); [`groups`] sorts them for
//!   browsing and [`presets`] are ready-made chains with a palette.
//! * [`Renderer`] runs a chain on the GPU when there is one (feature `gpu`), else on the CPU.
//! * [`radiance`] lights a scene of lights, walls and glow with soft shadows (radiance cascades).
//!
//! ```
//! use pixshade::{cpu, Chain, ShaderPalette};
//!
//! let chain = Chain::parse("plasma|vignette").unwrap();
//! let bgra = cpu::render(&chain, 64, 32, 1.5, 1.0, &ShaderPalette::cyberpunk());
//! assert_eq!(bgra.len(), 64 * 32 * 4);
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![allow(
    clippy::needless_range_loop,
    reason = "the shader sources are also compiled by rust-gpu, which cannot lower iterators"
)]
#![allow(
    clippy::manual_range_contains,
    reason = "the shader sources are also compiled by rust-gpu, which cannot lower `contains`"
)]

#[cfg(not(feature = "std"))]
extern crate core as std;

#[cfg(feature = "std")]
mod chain;
#[cfg(feature = "std")]
pub mod cpu;
mod ctx;
mod frame;
#[cfg(feature = "gpu")]
pub mod gpu;
#[cfg(feature = "std")]
pub mod groups;
mod prelude;
#[cfg(feature = "std")]
pub mod presets;
#[cfg(feature = "std")]
mod renderer;
#[allow(
    missing_docs,
    clippy::wildcard_imports,
    clippy::too_many_lines,
    clippy::cognitive_complexity,
    clippy::too_many_arguments,
    unused_imports,
    unused_qualifications,
    clippy::allow_attributes_without_reason,
    reason = "shader sources: written for rust-gpu as much as for the host (glob imports of the maths, a prelude that is empty \
              here, long straight-line functions); what they draw is documented in the catalogue"
)]
mod shaders;
#[cfg(feature = "std")]
mod th_groups;
mod typed;
// The shader sources refer to each other as `crate::matrix` etc. (also in the GPU build).
use shaders::{matrix, pixel, retro2};

/// The maths the shaders are written in: the crate [`pixshade_math`].
pub use pixshade_math as math;
/// Light with soft shadows (radiance cascades): the crate [`pixshade_radiance`].
#[cfg(feature = "std")]
pub use pixshade_radiance as radiance;

#[cfg(feature = "std")]
pub use chain::{Chain, ChainError};
pub use ctx::{Ctx, ShaderPalette};
pub use frame::Frame;
pub use math::{Vec2, Vec3, vec2, vec3};
#[cfg(feature = "std")]
pub use presets::Preset;
#[cfg(feature = "std")]
pub use renderer::{CPU_MAX_PIXELS, Renderer};
pub use typed::{Effect, Generator};

/// The look a shader belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Family {
    /// Neon grids, rainy megacities, HUDs and glitches.
    Cyberpunk,
    /// Material 3 shapes and motion.
    Material3,
    /// Digital rain and phosphor green.
    Matrix,
    /// Terminals, test cards and old screens.
    Retro,
    /// Pixel-art scenes and palettes.
    Pixel,
    /// Plasma, stars, water, fire.
    Nature,
    /// Re-implementations of the ghostty-shaders collection.
    Ghostty,
    /// Hand-painted anime looks and cel-shaded 3D.
    Ghibli,
    /// Sacred geometry, hyperspace tunnels and visionary-art effects.
    Dmt,
    /// The shader backgrounds and foregrounds of the legendary Porsche app themes, each in its own colours.
    Legendary,
}

impl Family {
    /// Every family, in catalogue order.
    pub const ALL: [Family; 10] = [
        Family::Cyberpunk,
        Family::Material3,
        Family::Matrix,
        Family::Retro,
        Family::Pixel,
        Family::Nature,
        Family::Ghostty,
        Family::Ghibli,
        Family::Dmt,
        Family::Legendary,
    ];
    /// A name to show.
    pub fn name(self) -> &'static str {
        match self {
            Family::Cyberpunk => "Cyberpunk",
            Family::Material3 => "Material 3",
            Family::Matrix => "Matrix",
            Family::Retro => "Retro terminals",
            Family::Pixel => "Pixel art",
            Family::Nature => "Cosmic & nature",
            Family::Ghostty => "Ghostty",
            Family::Ghibli => "Ghibli",
            Family::Dmt => "DMT Hyperspace",
            Family::Legendary => "Legendary themes",
        }
    }
    /// The id of a generator that makes a good input for this family's post effects.
    pub fn default_source(self) -> &'static str {
        match self {
            Family::Cyberpunk => "neon_city",
            Family::Material3 => "m3_blobs",
            Family::Matrix | Family::Retro | Family::Ghostty => "terminal_scene",
            Family::Ghibli => "gh_meadow",
            Family::Dmt => "dmt_flower_of_life",
            Family::Legendary => "winter_snow_back",
            Family::Pixel => "platformer",
            Family::Nature => "plasma",
        }
    }
    /// The palette that suits the family best.
    pub fn palette(self) -> ShaderPalette {
        match self {
            Family::Cyberpunk | Family::Nature => ShaderPalette::cyberpunk(),
            Family::Material3 => ShaderPalette::material3(),
            Family::Matrix | Family::Ghostty => ShaderPalette::matrix(),
            Family::Retro => ShaderPalette::amber(),
            Family::Pixel => ShaderPalette::metroidvania(),
            Family::Ghibli => ShaderPalette::ghibli(),
            Family::Dmt => ShaderPalette::hyperspace(),
            Family::Legendary => ShaderPalette::cyberpunk(),
        }
    }
}

/// A generator's function: a colour for a `uv`.
pub type GenFn = fn(Vec2, &Ctx) -> Vec3;
/// A post effect's function: a colour for a `uv`, from the picture before it.
pub type PostFn = fn(&Frame, Vec2, &Ctx) -> Vec3;

/// Whether a shader makes a picture or changes one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Makes a picture from nothing.
    Generator,
    /// Changes the picture before it.
    Post,
}

#[derive(Clone, Copy)]
enum Func {
    Gen(GenFn),
    Post(PostFn),
}

/// One catalogued shader.
#[derive(Clone, Copy)]
pub struct Info {
    /// The id a chain names it by.
    pub id: &'static str,
    /// A name to show.
    pub name: &'static str,
    /// The look it belongs to.
    pub family: Family,
    /// One line about it.
    pub desc: &'static str,
    /// Generator or post effect.
    pub kind: Kind,
    func: Func,
}

impl Info {
    /// A generator.
    pub const fn generator(
        id: &'static str,
        name: &'static str,
        family: Family,
        desc: &'static str,
        f: GenFn,
    ) -> Self {
        Self {
            id,
            name,
            family,
            desc,
            kind: Kind::Generator,
            func: Func::Gen(f),
        }
    }
    /// A post effect.
    pub const fn post(
        id: &'static str,
        name: &'static str,
        family: Family,
        desc: &'static str,
        f: PostFn,
    ) -> Self {
        Self {
            id,
            name,
            family,
            desc,
            kind: Kind::Post,
            func: Func::Post(f),
        }
    }
    /// Whether it makes a picture from nothing (the first place of a chain).
    pub fn is_generator(&self) -> bool {
        self.kind == Kind::Generator
    }
    /// The colour a generator gives at `uv` (0..1, y down), or `None` for a post effect, which needs
    /// the picture before it. A host that draws pixel by pixel calls this instead of [`cpu::render`].
    pub fn generate(&self, uv: Vec2, ctx: &Ctx) -> Option<Vec3> {
        match self.func {
            Func::Gen(f) => Some(f(uv, ctx)),
            Func::Post(_) => None,
        }
    }
}

impl Info {
    /// The colour a post effect gives at `uv` (0..1, y down), from the picture before it, or `None` for a generator.
    pub fn apply(&self, frame: &Frame, uv: Vec2, ctx: &Ctx) -> Option<Vec3> {
        match self.func {
            Func::Post(f) => Some(f(frame, uv, ctx)),
            Func::Gen(_) => None,
        }
    }
}

impl core::fmt::Debug for Info {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Info")
            .field("id", &self.id)
            .field("family", &self.family)
            .field("kind", &self.kind)
            .finish()
    }
}

/// Every built-in shader, families together.
#[cfg(feature = "std")]
pub fn catalog() -> &'static [Info] {
    static ALL: std::sync::OnceLock<Vec<Info>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| shaders::TABLES.concat())
}

/// Every built-in shader, families together, without an allocator (what [`catalog`] lists, for `no_std`).
pub fn all() -> impl Iterator<Item = &'static Info> {
    shaders::TABLES.iter().flat_map(|t| t.iter())
}

/// Looks a shader up by id.
pub fn by_id(id: &str) -> Option<&'static Info> {
    all().find(|s| s.id == id)
}

/// The shaders of one family.
pub fn of_family(f: Family) -> impl Iterator<Item = &'static Info> {
    all().filter(move |s| s.family == f)
}

/// The README's examples, run as tests.
#[cfg(all(doctest, feature = "std"))]
#[doc = include_str!("../README.md")]
struct Readme;

#[cfg(all(test, feature = "std"))]
mod tests {
    use super::*;

    #[test]
    fn a_generator_gives_a_colour_and_a_post_effect_none() {
        let ctx = Ctx::new(8, 8, 0.0, ShaderPalette::cyberpunk());
        let uv = vec2(0.5, 0.5);
        let plasma = by_id("plasma").unwrap();
        assert!(plasma.generate(uv, &ctx).is_some());
        assert!(by_id("crt").unwrap().generate(uv, &ctx).is_none());
        // the same colour the CPU renderer puts there
        let c = plasma.generate(vec2(0.5 / 8.0, 0.5 / 8.0), &ctx).unwrap();
        let px = cpu::render_float(
            &Chain::parse("plasma").unwrap(),
            8,
            8,
            0.0,
            1.0,
            &ShaderPalette::cyberpunk(),
        );
        assert_eq!(px[0], c);
    }

    #[test]
    fn ids_are_unique_and_found() {
        let mut seen = std::collections::HashSet::new();
        for s in catalog() {
            assert!(seen.insert(s.id), "duplicate {}", s.id);
            assert_eq!(by_id(s.id).unwrap().id, s.id);
        }
        assert!(catalog().len() >= 200, "{}", catalog().len());
    }

    #[test]
    fn every_family_has_generators_a_source_of_its_own_kind_and_is_listed_once() {
        for f in Family::ALL {
            assert!(of_family(f).any(Info::is_generator), "{}", f.name());
            assert!(of_family(f).all(|s| s.family == f));
            let src = by_id(f.default_source()).unwrap();
            assert!(src.is_generator(), "{}", src.id);
        }
        let listed: usize = Family::ALL.iter().map(|f| of_family(*f).count()).sum();
        assert_eq!(listed, catalog().len());
    }

    #[test]
    fn a_chain_of_shaders_is_held_to_the_same_order_as_one_of_ids() {
        let (bars, crt) = (by_id("bars").unwrap(), by_id("crt").unwrap());
        assert_eq!(Chain::of(&[bars, crt]).unwrap().text(), "bars|crt");
        assert_eq!(Chain::of(&[]).unwrap_err(), ChainError::Empty);
        assert_eq!(
            Chain::of(&[crt]).unwrap_err(),
            ChainError::Order("crt".into())
        );
        assert_eq!(
            Chain::of(&[bars, bars]).unwrap_err(),
            ChainError::Order("bars".into())
        );
    }

    #[test]
    fn a_chain_is_a_generator_then_post_effects() {
        assert!(Chain::parse("plasma").is_ok());
        assert_eq!(
            Chain::parse("neon_grid | crt|vignette").unwrap().text(),
            "neon_grid|crt|vignette"
        );
        assert_eq!(Chain::parse("").unwrap_err(), ChainError::Empty);
        assert_eq!(
            Chain::parse("nope").unwrap_err(),
            ChainError::Unknown("nope".into())
        );
        assert_eq!(
            Chain::parse("crt").unwrap_err(),
            ChainError::Order("crt".into())
        );
        assert_eq!(
            Chain::parse("plasma|tv_snow").unwrap_err(),
            ChainError::Order("tv_snow".into())
        );
    }
}
