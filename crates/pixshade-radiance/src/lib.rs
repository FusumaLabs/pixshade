//! # Radiance cascades: 2D light transport with shadows, in a few passes
//!
//! A solver for how light spreads through a flat scene: lights shine, walls block, coloured gas
//! glows and dims what is behind it. For every pixel it returns the **mean intensity** (the light
//! arriving from all directions, averaged), which is what a surface at that pixel would be lit by.
//! Soft shadows, light around corners of an opening and lit rims on the edges facing a light all
//! come out of it without being asked for.
//!
//! It runs on the CPU (all cores, or as many as [`Solver::with_threads`] allows) and is the
//! reference for GPU ports: every step below is one full-screen pass, so it maps onto fragment or
//! compute shaders (see "Porting to a GPU").
//!
//! ## Source
//!
//! C. M. J. Osborne and A. Sannikov, *Radiance Cascades: A Novel High-Resolution Formal Solution
//! for Multidimensional Non-LTE Radiative Transfer*, RAS Techniques and Instruments (2024),
//! [arXiv:2408.14425](https://arxiv.org/abs/2408.14425),
//! [doi:10.1093/rasti/rzae062](https://doi.org/10.1093/rasti/rzae062).
//! The method is A. Sannikov's (first used for real-time global illumination in games); the paper
//! states it as a formal solution of the radiative transfer equation, which is the form used here.
//!
//! ## The problem
//!
//! Along a ray, radiance `I` changes by emission and absorption (the transfer equation):
//!
//! ```text
//! dI/ds = χ (S − I)
//! ```
//!
//! `χ` is how strongly the medium absorbs per pixel of path ([`Cell::absorption`]) and `S` the
//! colour it glows with ([`Cell::source`]). Across a stretch of length `Δs` with constant `χ`
//! and `S` this solves exactly to
//!
//! ```text
//! I_out = I_in · e^(−χΔs) + S · (1 − e^(−χΔs))
//! ```
//!
//! A wall is a cell with a large `χ` and `S = 0`, a light a large `χ` and `S` = its colour, a glow
//! (smoke, a firework's sparks) a small `χ`. The wanted result is, at every point `x`,
//!
//! ```text
//! J(x) = 1/2π ∮ I(x, ω) dω
//! ```
//!
//! **The cost problem.** Casting `N` rays from each of `P` pixels to the edge of the scene costs
//! `P · N · L` steps (`L` the scene size), and `N` must grow with `L`: a light of size `r` at
//! distance `d` covers an angle of about `r/d`, so far lights fall between the rays ("ray
//! effects", the spokes of a brute-force render). Radiance cascades get the same quality for a
//! cost that does not depend on `N`.
//!
//! ## The observation it rests on (the penumbra condition)
//!
//! Near a point, light changes quickly with **position** but slowly with **direction** (one
//! nearby light fills a wide angle, and a step to the side changes it a lot). Far away it is the
//! other way round: distant lights are small, so direction matters a lot, but moving a little
//! barely changes what is seen. So:
//!
//! * light from **near** needs many sample positions and few directions,
//! * light from **far** needs few sample positions and many directions.
//!
//! A single grid of rays cannot be both; a cascade of grids, each responsible for one distance
//! band, can.
//!
//! ## The cascades
//!
//! Cascade `i` is a grid of **probes**. Each probe casts rays only over its own band of
//! distances, the **interval** `[tᵢ, tᵢ₊₁)`. Going up one cascade:
//!
//! | | cascade 0 | cascade i |
//! |---|---|---|
//! | probe spacing | `Δ₀` | `Δ₀ · 2ⁱ` |
//! | directions per probe | `N₀` | `N₀ · 4ⁱ` |
//! | interval start `tᵢ` | `0` | `l₀ · (4ⁱ − 1) / 3` |
//! | interval length | `l₀` | `l₀ · 4ⁱ` |
//!
//! The probes get 4× fewer (half as many per axis) while the directions get 4× more, so **every
//! cascade holds the same number of rays**. Each band is 4× longer but starts 4× further out, so
//! the angle a light covers relative to the angle between rays stays the same in every band:
//! that is the penumbra condition, met at every distance. Enough cascades are used for the last
//! band to reach the far corner of the scene ([`Cascades::count`]).
//!
//! Directions are spread evenly: ray `k` of `Nᵢ` points at `θ = 2π (k + ½) / Nᵢ`. The four rays
//! `4k … 4k+3` of cascade `i+1` split the angle of ray `k` of cascade `i` into quarters, which is
//! what makes merging possible.
//!
//! ## The algorithm
//!
//! 1. **Distance field** (once per scene). For every pixel, the distance to the nearest pixel that
//!    absorbs anything (two-pass chamfer transform). Rays use it to jump through empty space.
//! 2. **Trace each cascade.** For each probe and direction, march the ray over the probe's interval
//!    only. Matter is crossed cell by cell with the exact length of the path in each cell, so the
//!    formula above holds exactly for a scene of cells (the paper's piecewise-constant solver).
//!    Keep two numbers: the light gathered on the interval, `Rᵢ`, and how much of what lies behind
//!    still gets through, the transmittance `Tᵢ` (1 in empty space, 0 behind a wall).
//! 3. **Merge from the top down.** The highest cascade has nothing behind it but what comes in
//!    over the scene's edge ([`Cascades::ambient`], black unless set). For every other cascade,
//!    the light beyond the end of a ray is what cascade `i+1` saw from there on:
//!
//!    ```text
//!    far      = Σ_bilinear  w_q · ¼ Σ_{c=0..3}  Iᵢ₊₁(q, 4k + c)
//!    Iᵢ(p, k) = Rᵢ(p, k) + Tᵢ(p, k) · far
//!    ```
//!
//!    `q` runs over the four cascade-`i+1` probes around probe `p`, with bilinear weights `w_q`;
//!    the inner sum averages the four finer directions inside ray `k`. After the merge, `Iᵢ` is
//!    the light along the whole ray to the edge of the scene, not only over its interval.
//!    Because merging goes top-down, a cascade is traced and merged in one pass and only two
//!    cascades are ever in memory.
//! 4. **Mean intensity.** At cascade 0 every probe averages its `N₀` merged directions:
//!    `J(p) = 1/N₀ Σₖ I₀(p, k)`. Pixels between probes take the bilinear mix (with `Δ₀ = 1`,
//!    one probe per pixel, there is nothing to mix).
//!
//! **Pre-averaging.** The cascade below only ever reads the mean of rays `4k … 4k+3`, so that mean
//! is what a cascade stores: a quarter of the memory, and one read per probe in the merge where
//! there would be four.
//!
//! **Probes beyond the edge.** Every cascade coarser than the pixels has one row and one column
//! of probes outside the scene on each side, so the pixels at the edge lie between four probes
//! like any other. With the lookup clamped to the scene instead (the paper notes this), the
//! edge takes its far light from probes that all sit further in and comes out up to 15 % wrong.
//!
//! **Cost.** With `P` pixels, each cascade casts `P · N₀ / Δ₀²` rays, and the march costs little in
//! empty space thanks to the distance field. `C` cascades cost `C · P · N₀ / Δ₀²` rays, with `C`
//! growing only with `log₄` of the scene size. A brute-force solve of the same quality needs many
//! hundreds of rays per pixel, each running to the edge of the scene ([`reference()`](fn@reference)).
//!
//! ## Artefacts, and the bilinear fix
//!
//! A ray of cascade `i` ends at a point reckoned from its own probe, while the rays of cascade
//! `i+1` that continue it start from probes up to `Δᵢ₊₁` away: the path has a gap and a kink
//! (parallax). With plain merging ([`Merge::Plain`], the default) that shows in two ways:
//!
//! * **rings** of a few per cent around a small bright light, where two cascades meet;
//! * **leaks**: a wall thinner than the spacing of the probes above can be stepped over, so a
//!   wall of one pixel lets some light through.
//!
//! The paper's **bilinear fix** ([`Merge::Bilinear`]) traces each ray four times, from its usual
//! start to where the matching rays of each of the four probes above start, merges each with that
//! one probe (no interpolation), and mixes the four results with the bilinear weights. Every path
//! is then unbroken: no leak through any wall, and about 40 % less error against brute force. It
//! costs four times the tracing of every cascade but the top one, about 4× the whole solve, so it
//! is something to ask for, not the default. Walls a few pixels thick do not need it.
//!
//! What stays in both: next to a light the first pixel or two are off (four directions see a
//! near light coarsely), and a shadow's edge is as soft as the cascades make it, not as the
//! light's size would.
//!
//! ## Cost
//!
//! Measured with `cargo run --release --example radiance_bench -- <threads>` on a 14-core Apple
//! laptop, **one thread** (a browser's wasm has one; not measured there), a [`Solver`] that is
//! kept. A scene of two blocks and a lamp:
//!
//! | layout | 48² | 96² | 192² | error against 512 rays per pixel (96²) |
//! |---|---|---|---|---|
//! | default | 0.7 ms | 3.6 ms | 13 ms | 6 % |
//! | `spacing: 2` | 0.2 ms | 1.0 ms | 3.7 ms | 15 % |
//! | `spacing: 2, directions: 8` | 0.4 ms | 2.0 ms | 7.2 ms | 15 % |
//! | `merge: Bilinear` | 3.3 ms | 15 ms | 50 ms | 4 % |
//! | `spacing: 2, merge: Bilinear` | 0.9 ms | 5.0 ms | 14 ms | 11 % |
//!
//! Cost grows with the number of pixels. On all cores the default takes about 1.5 ms at 96² and
//! 4.5 ms at 192². For ambient light behind a UI `spacing: 2` is about 3.5 times cheaper and the
//! difference is a softer penumbra; more directions at spacing 2 does not buy accuracy. A UI that
//! only wants soft light solves at a fraction of its size and scales the result up.
//!
//! ## Porting to a GPU
//!
//! Each cascade is one texture of `(w/Δᵢ) × (h/Δᵢ)` probes, each `Nᵢ / 4` texels with
//! pre-averaging (a fragment casts its four rays and stores their mean). Lay it out direction
//! first, one block of all probes per direction: all cascades then have the same texture size and
//! the bilinear mix of four probes is one filtered texture read.
//!
//! * One pass builds the distance field: jump flooding, about `log₂(size)` passes, and only when
//!   the scene changes.
//! * One pass per cascade, from the top down, traces and merges, reading the cascade above it.
//! * One last pass averages cascade 0 into the light map that surfaces sample.
//!
//! At a quarter of the screen size this is about 5 cascades, so 5–6 full-screen passes a frame.
//! The light map can be refreshed at a lower rate than the screen.
//!
//! ```
//! use pixshade_radiance::{solve, vec3, Cascades, Cell, Scene};
//!
//! let mut scene = Scene::new(64, 64);
//! scene.fill_disc(12.0, 32.0, 4.0, Cell::light(vec3(1.0, 0.8, 0.4)));
//! scene.fill_rect(30.0, 16.0, 34.0, 48.0, Cell::wall());
//! let light = solve(&scene, &Cascades::default());
//! assert_eq!(light.len(), 64 * 64);
//! // behind the wall is darker than at the same distance in the open
//! assert!(light[32 * 64 + 52].x < light[(32 - 20) * 64 + 28].x);
//! ```

pub use pixshade_math::{Vec3, vec3};
use std::f32::consts::TAU;

/// Absorption of [`Cell::wall`] and [`Cell::light`] per pixel: `e^(−64)`, so nothing gets through.
const OPAQUE: f32 = 64.0;
/// Below this transmittance a ray is treated as fully blocked.
const BLOCKED: f32 = 1e-4;
/// The chamfer distance (steps of 1 and √2) overestimates the true distance by up to 8.24 %.
const CHAMFER_SAFE: f32 = 0.92;
/// Half the diagonal of a pixel twice over: from a point to its cell centre, and from a
/// matter cell's centre to its edge.
const CELL_SLACK: f32 = 1.5;
/// A jump through empty space shorter than this is not worth leaving the cell walk for.
const MIN_JUMP: f32 = 1.0;
/// Cascades are capped here; `4^16` directions would not fit any memory anyway.
const MAX_CASCADES: u32 = 16;
/// Fewer values than this per thread are filled faster without starting the thread.
const PER_THREAD: usize = 256;

/// One pixel of the medium light travels through.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Cell {
    /// How strongly the cell absorbs, per pixel of path (`χ`). `0` is empty space.
    pub absorption: f32,
    /// The colour the cell glows with (`S`): what a ray inside it tends to when it is thick.
    pub source: Vec3,
}

impl Cell {
    /// Empty space.
    pub const EMPTY: Cell = Cell {
        absorption: 0.0,
        source: vec3(0.0, 0.0, 0.0),
    };

    /// Opaque and black: blocks light and casts shadows.
    pub const fn wall() -> Cell {
        Cell {
            absorption: OPAQUE,
            source: vec3(0.0, 0.0, 0.0),
        }
    }

    /// Opaque and shining with `colour`.
    pub const fn light(colour: Vec3) -> Cell {
        Cell {
            absorption: OPAQUE,
            source: colour,
        }
    }

    /// Partly transparent glow (smoke, sparks): `absorption` per pixel, around `0.05`–`0.5`.
    pub const fn glow(colour: Vec3, absorption: f32) -> Cell {
        Cell {
            absorption,
            source: colour,
        }
    }
}

/// A grid of [`Cell`]s, one per pixel, row by row. Cell `(x, y)` covers `[x, x+1) × [y, y+1)`.
#[derive(Debug, Clone, PartialEq)]
pub struct Scene {
    width: u32,
    height: u32,
    cells: Vec<Cell>,
}

impl Scene {
    /// An empty scene of `width × height` pixels.
    pub fn new(width: u32, height: u32) -> Scene {
        Scene {
            width,
            height,
            cells: vec![Cell::EMPTY; width as usize * height as usize],
        }
    }

    /// Width in pixels.
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Height in pixels.
    pub fn height(&self) -> u32 {
        self.height
    }

    /// The cell at `(x, y)`, or [`Cell::EMPTY`] outside the scene.
    pub fn cell(&self, x: u32, y: u32) -> Cell {
        if x < self.width && y < self.height {
            self.cells[self.index(x, y)]
        } else {
            Cell::EMPTY
        }
    }

    /// Sets the cell at `(x, y)`; outside the scene nothing happens.
    pub fn set(&mut self, x: u32, y: u32, cell: Cell) {
        if x < self.width && y < self.height {
            let i = self.index(x, y);
            self.cells[i] = cell;
        }
    }

    /// Empties every cell, keeping the size (and the memory): for a scene that is redrawn each
    /// frame.
    pub fn clear(&mut self) {
        self.cells.fill(Cell::EMPTY);
    }

    /// Sets every cell whose centre lies in `[x0, x1) × [y0, y1)`.
    pub fn fill_rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, cell: Cell) {
        self.fill(
            (x0, y0, x1, y1),
            |x, y| x >= x0 && x < x1 && y >= y0 && y < y1,
            cell,
        );
    }

    /// Sets every cell whose centre lies within `r` of `(cx, cy)`.
    pub fn fill_disc(&mut self, cx: f32, cy: f32, r: f32, cell: Cell) {
        self.fill(
            (cx - r, cy - r, cx + r, cy + r),
            |x, y| (x - cx).hypot(y - cy) <= r,
            cell,
        );
    }

    /// Sets the cells whose centre is `inside`, looking only at those the box `bounds`
    /// (`x0, y0, x1, y1`) touches.
    fn fill(
        &mut self,
        bounds: (f32, f32, f32, f32),
        inside: impl Fn(f32, f32) -> bool,
        cell: Cell,
    ) {
        // `as u32` saturates: below zero is 0, not a number is 0, too large is the last cell.
        let lo = |v: f32| v.floor().max(0.0) as u32;
        let hi = |v: f32, n: u32| (v.ceil().max(0.0) as u32).min(n);
        for y in lo(bounds.1)..hi(bounds.3, self.height) {
            for x in lo(bounds.0)..hi(bounds.2, self.width) {
                if inside(x as f32 + 0.5, y as f32 + 0.5) {
                    self.set(x, y, cell);
                }
            }
        }
    }

    fn index(&self, x: u32, y: u32) -> usize {
        y as usize * self.width as usize + x as usize
    }
}

/// How a cascade takes the light of the cascade above it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Merge {
    /// Each ray ends at its own length and continues with the bilinear mix of the four probes
    /// above. Cheapest. Next to a small bright light it shows faint rings, and a wall thinner than
    /// the probe spacing above it lets some light through.
    #[default]
    Plain,
    /// The paper's *bilinear fix*: each ray is traced four times, once to where the matching rays
    /// of each of the four probes above start, so every path is unbroken. Fainter rings and no
    /// leaks, for about four times the time.
    Bilinear,
}

/// How the cascades are laid out. The defaults are the cheapest layout that lights a scene well;
/// what costs more ([`Merge::Bilinear`]) is asked for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cascades {
    /// Probe spacing of cascade 0 in pixels (`Δ₀`); `1` is one probe per pixel. Each cascade
    /// doubles it.
    pub spacing: u32,
    /// Ray directions per probe in cascade 0 (`N₀`). Each cascade has 4× as many.
    pub directions: u32,
    /// Ray length of cascade 0 in pixels (`l₀`). Each cascade's interval is 4× longer.
    pub interval: f32,
    /// How cascades are joined: [`Merge::Plain`] (the default) or the dearer, cleaner
    /// [`Merge::Bilinear`].
    pub merge: Merge,
    /// Light that comes in from beyond the scene's edge, the same from every side (a sky).
    /// Black by default: the scene sits in the dark.
    pub ambient: Vec3,
}

impl Default for Cascades {
    fn default() -> Cascades {
        Cascades {
            spacing: 1,
            directions: 4,
            interval: 1.0,
            merge: Merge::Plain,
            ambient: vec3(0.0, 0.0, 0.0),
        }
    }
}

impl Cascades {
    /// Number of cascades for a `width × height` scene: enough for the last interval to end
    /// beyond the scene's diagonal.
    pub fn count(&self, width: u32, height: u32) -> u32 {
        let c = self.sanitized();
        let diagonal = (width as f32).hypot(height as f32);
        let mut n = 1;
        while n < MAX_CASCADES && interval_start(c.interval, n) < diagonal {
            n += 1;
        }
        n
    }

    /// Replaces values that would break the solve (zero, negative, not a number) with defaults.
    fn sanitized(&self) -> Cascades {
        let d = Cascades::default();
        let positive = |v: f32, fallback: f32| {
            if v.is_finite() && v > 0.0 {
                v
            } else {
                fallback
            }
        };
        let light = |v: f32| if v.is_finite() { v.max(0.0) } else { 0.0 };
        Cascades {
            spacing: self.spacing.max(1),
            directions: self.directions.max(1),
            interval: positive(self.interval, d.interval),
            merge: self.merge,
            ambient: vec3(
                light(self.ambient.x),
                light(self.ambient.y),
                light(self.ambient.z),
            ),
        }
    }
}

/// Mean intensity `J` (light from all directions, averaged) at every pixel of `scene`, row by
/// row, `width × height` long. See the module docs for the algorithm. To solve every frame, keep
/// a [`Solver`]: it does the same without asking for memory each time.
pub fn solve(scene: &Scene, cascades: &Cascades) -> Vec<Vec3> {
    solve_on(0, scene, cascades)
}

/// [`solve`] on at most `threads` threads (`1` runs on the calling thread and spawns nothing, `0`
/// is one per core). For a host that has its own pool or wants to keep cores free for the rest of
/// the frame. [`Solver::with_threads`] is the same for a solver that is kept.
pub fn solve_on(threads: usize, scene: &Scene, cascades: &Cascades) -> Vec<Vec3> {
    let mut solver = Solver::with_threads(threads);
    solver.solve(scene, cascades);
    solver.out
}

/// The working memory of [`solve`], kept between solves: after the first one, a solve of a scene
/// of the same size allocates nothing.
///
/// ```
/// use pixshade_radiance::{vec3, Cascades, Cell, Scene, Solver};
///
/// let mut scene = Scene::new(32, 32);
/// let mut solver = Solver::new();
/// for frame in 0..3 {
///     scene.clear();
///     scene.fill_disc(8.0 + frame as f32, 16.0, 3.0, Cell::light(vec3(1.0, 1.0, 1.0)));
///     let light = solver.solve(&scene, &Cascades::default());
///     assert_eq!(light.len(), 32 * 32);
/// }
/// ```
#[derive(Debug, Clone, Default)]
pub struct Solver {
    /// The most threads a solve may use; 0 is one per core.
    threads: usize,
    levels: Vec<Level>,
    /// The ray directions of the cascade being traced.
    dirs: Vec<(f32, f32)>,
    field: Vec<f32>,
    rays: Vec<Vec3>,
    upper: Vec<Vec3>,
    out: Vec<Vec3>,
}

impl Solver {
    /// A solver with no memory yet.
    pub fn new() -> Solver {
        Solver::default()
    }

    /// A solver that uses at most `threads` threads (0: one per core, the default). With 1 it
    /// runs where it is called and starts none, which is also what happens on a machine with one
    /// core or none to give (a browser's wasm).
    pub fn with_threads(threads: usize) -> Solver {
        Solver {
            threads,
            ..Solver::default()
        }
    }

    /// The same as [`solve`]; the result lives until the next solve.
    pub fn solve(&mut self, scene: &Scene, cascades: &Cascades) -> &[Vec3] {
        let (w, h) = (scene.width, scene.height);
        self.out.clear();
        if w == 0 || h == 0 {
            return &self.out;
        }
        let c = cascades.sanitized();
        distance_field(scene, &mut self.field);
        let field = &self.field;
        self.levels.clear();
        let mut reach = (w as f32 - 0.5, h as f32 - 0.5);
        for i in 0..c.count(w, h) {
            let level = Level::new(&c, i, reach);
            reach = level.reach();
            self.levels.push(level);
        }
        let mut above: Option<&Level> = None;
        for level in self.levels.iter().rev() {
            self.rays.clear();
            self.rays.resize(level.len(), Vec3::default());
            self.dirs.clear();
            self.dirs
                .extend((0..level.dirs).map(|k| direction(k as usize, level.dirs)));
            let up = above.map(|l| (l, self.upper.as_slice()));
            let tracer = Tracer {
                scene,
                field,
                level,
                dirs: &self.dirs,
                up,
                merge: c.merge,
                ambient: c.ambient,
            };
            par_fill(self.threads, &mut self.rays, |n| tracer.stored(n));
            core::mem::swap(&mut self.rays, &mut self.upper);
            above = Some(level);
        }
        // `upper` now holds cascade 0, already averaged over its directions: J at each probe.
        let Some(level) = above else {
            return &self.out;
        };
        if level.spacing == 1.0 {
            core::mem::swap(&mut self.out, &mut self.upper);
        } else {
            let probes = &self.upper;
            self.out.resize(w as usize * h as usize, Vec3::default());
            par_fill(self.threads, &mut self.out, |n| {
                let (x, y) = ((n % w as usize) as f32 + 0.5, (n / w as usize) as f32 + 0.5);
                level
                    .bilinear((x, y))
                    .iter()
                    .fold(Vec3::default(), |a, &(p, wt)| a + probes[p] * wt)
            });
        }
        &self.out
    }
}

/// A quick picture of a solved scene, 3 bytes (RGB) per pixel, row by row: empty space and walls
/// lit by `light` (walls by the light just outside their edge, since none gets in), lights and
/// glow in their own colour, all tone mapped. `exposure` scales the light; `1.0` suits lights
/// of brightness around 1–4.
pub fn picture(scene: &Scene, light: &[Vec3], exposure: f32) -> Vec<u8> {
    let (w, h) = (scene.width, scene.height);
    let at = |x: u32, y: u32| {
        light
            .get(
                y.min(h.saturating_sub(1)) as usize * w as usize
                    + x.min(w.saturating_sub(1)) as usize,
            )
            .copied()
            .unwrap_or_default()
    };
    let mut out = Vec::with_capacity(w as usize * h as usize * 3);
    for y in 0..h {
        for x in 0..w {
            let cell = scene.cell(x, y);
            let wall = cell.absorption > OPAQUE * 0.5 && cell.source == Vec3::default();
            let (base, lit) =
                if wall {
                    let n = [
                        at(x.saturating_sub(1), y),
                        at(x + 1, y),
                        at(x, y.saturating_sub(1)),
                        at(x, y + 1),
                    ];
                    let rim = n.into_iter().fold(Vec3::default(), |a, b| {
                        if b.luma() > a.luma() { b } else { a }
                    });
                    (vec3(0.16, 0.17, 0.2), rim * 0.8)
                } else if cell.absorption > 0.0 {
                    (cell.source, at(x, y))
                } else {
                    (vec3(0.02, 0.03, 0.07), at(x, y))
                };
            let c = base + lit * (1.2 * exposure);
            out.extend(
                [c.x, c.y, c.z]
                    .map(|v| (v.max(0.0) / (1.0 + v.max(0.0)) * 1.3 * 255.0).min(255.0) as u8),
            );
        }
    }
    out
}

/// Brute force for comparison: `rays` evenly spread rays from every pixel centre, each marched to
/// the edge of the scene, with nothing coming in from beyond it. Slow; costs `rays` times the
/// scene size per pixel.
pub fn reference(scene: &Scene, rays: u32) -> Vec<Vec3> {
    let (w, h) = (scene.width, scene.height);
    let rays = rays.max(1);
    let mut field = Vec::new();
    distance_field(scene, &mut field);
    let end = (w as f32).hypot(h as f32) + 1.0;
    let mut out = vec![Vec3::default(); w as usize * h as usize];
    par_fill(0, &mut out, |n| {
        let origin = ((n % w as usize) as f32 + 0.5, (n / w as usize) as f32 + 0.5);
        let mut sum = Vec3::default();
        for k in 0..rays {
            let dir = direction(k as usize, rays);
            sum = sum + march(scene, &field, origin, along(origin, dir, end)).0;
        }
        sum / rays as f32
    });
    out
}

/// Where interval `i` starts: `l₀ (4ⁱ − 1) / 3`, the sum of the lengths before it.
fn interval_start(l0: f32, i: u32) -> f32 {
    l0 * (4f32.powi(i as i32) - 1.0) / 3.0
}

/// Ray `k` of `dirs`: `θ = 2π (k + ½) / dirs`.
fn direction(k: usize, dirs: u32) -> (f32, f32) {
    let angle = TAU * (k as f32 + 0.5) / dirs as f32;
    (angle.cos(), angle.sin())
}

/// The point `t` along `dir` from `p`.
fn along(p: (f32, f32), dir: (f32, f32), t: f32) -> (f32, f32) {
    (p.0 + dir.0 * t, p.1 + dir.1 * t)
}

/// The layout of one cascade.
#[derive(Debug, Clone)]
struct Level {
    spacing: f32,
    /// Probes before the scene's first pixel, per axis: 1 where the grid is coarser than the
    /// pixels, so that the edge pixels too lie between four probes.
    pad: f32,
    cols: u32,
    rows: u32,
    dirs: u32,
    /// Rays averaged into one stored value: the four that share a ray of the cascade below, or
    /// all of them in cascade 0.
    group: u32,
    start: f32,
    end: f32,
}

impl Level {
    /// Cascade `i`, with enough probes to surround every point up to `reach` (the last pixel
    /// centre for cascade 0, the last probe of the cascade below for the others). Without the
    /// probes beyond the edge, a point near it would take its far light from probes that all sit
    /// further in, and come out too bright or too dark.
    fn new(c: &Cascades, i: u32, reach: (f32, f32)) -> Level {
        let spacing = (c.spacing << i) as f32;
        let dirs = c.directions * 4u32.pow(i);
        let pad = if spacing > 1.0 { 1.0 } else { 0.0 };
        let count = |reach: f32| ((reach / spacing + 0.5 + pad).ceil() as u32).max(1);
        Level {
            spacing,
            pad,
            cols: count(reach.0),
            rows: count(reach.1),
            dirs,
            group: if i == 0 { dirs } else { 4 },
            start: interval_start(c.interval, i),
            end: interval_start(c.interval, i + 1),
        }
    }

    /// The centre of the last probe.
    fn reach(&self) -> (f32, f32) {
        self.probe_centre(self.probes() - 1)
    }

    fn probes(&self) -> usize {
        self.cols as usize * self.rows as usize
    }

    /// Stored values per probe.
    fn stored(&self) -> usize {
        (self.dirs / self.group) as usize
    }

    fn len(&self) -> usize {
        self.probes() * self.stored()
    }

    fn probe_centre(&self, probe: usize) -> (f32, f32) {
        let (x, y) = (probe % self.cols as usize, probe / self.cols as usize);
        (
            (x as f32 + 0.5 - self.pad) * self.spacing,
            (y as f32 + 0.5 - self.pad) * self.spacing,
        )
    }

    /// The four probes around `pos` with their bilinear weights.
    fn bilinear(&self, pos: (f32, f32)) -> [(usize, f32); 4] {
        let axis = |v: f32, n: u32| {
            let g = (v / self.spacing - 0.5 + self.pad).clamp(0.0, (n - 1) as f32);
            let i0 = g.floor() as u32;
            (i0, (i0 + 1).min(n - 1), g - i0 as f32)
        };
        let (x0, x1, fx) = axis(pos.0, self.cols);
        let (y0, y1, fy) = axis(pos.1, self.rows);
        let at = |x: u32, y: u32| y as usize * self.cols as usize + x as usize;
        [
            (at(x0, y0), (1.0 - fx) * (1.0 - fy)),
            (at(x1, y0), fx * (1.0 - fy)),
            (at(x0, y1), (1.0 - fx) * fy),
            (at(x1, y1), fx * fy),
        ]
    }
}

/// The cascade above, as one probe sees it.
struct Above<'a> {
    level: &'a Level,
    /// What it stored.
    light: &'a [Vec3],
    /// Its four probes around the probe, with their bilinear weights.
    around: [(usize, f32); 4],
}

/// Traces one cascade and joins it to the one above.
struct Tracer<'a> {
    scene: &'a Scene,
    field: &'a [f32],
    level: &'a Level,
    /// The direction of each of its rays.
    dirs: &'a [(f32, f32)],
    /// The cascade above and what it stored; `None` for the top one.
    up: Option<(&'a Level, &'a [Vec3])>,
    merge: Merge,
    ambient: Vec3,
}

impl Tracer<'_> {
    /// Stored value `n` of the cascade: the mean of one group of rays of one probe, each already
    /// joined to the light beyond it (pre-averaging: the cascade below reads one value where it
    /// would read four).
    fn stored(&self, n: usize) -> Vec3 {
        let level = self.level;
        let (probe, g) = (n / level.stored(), n % level.stored());
        let origin = level.probe_centre(probe);
        let above = self.up.map(|(level, light)| Above {
            level,
            light,
            around: level.bilinear(origin),
        });
        // How far the rays of this probe get from it: when nothing absorbs within that, they
        // are not traced at all. In a scene that is mostly empty this is most rays of the lower
        // cascades.
        let reach = match &above {
            // the paths bend towards probes up to √2 spacings away
            Some(up) if self.merge == Merge::Bilinear => level.end + up.level.spacing * 1.5,
            _ => level.end,
        };
        let open = self.empty_around(origin) >= reach;
        let group = level.group as usize;
        let mut sum = Vec3::default();
        for k in g * group..(g + 1) * group {
            sum = sum + self.ray(origin, k, open, above.as_ref());
        }
        sum / group as f32
    }

    /// A radius around `p` in which nothing absorbs (0 when unknown).
    fn empty_around(&self, p: (f32, f32)) -> f32 {
        let (w, h) = (self.scene.width as f32, self.scene.height as f32);
        if p.0 >= 0.0 && p.1 >= 0.0 && p.0 < w && p.1 < h {
            self.field[self.scene.index(p.0 as u32, p.1 as u32)] * CHAMFER_SAFE - CELL_SLACK
        } else {
            0.0
        }
    }

    /// The light along ray `k` of the probe at `origin`, to the edge of the scene. `open`: the
    /// ray crosses only empty space on its own interval. `above`: the cascade above, what it
    /// stored and its four probes around `origin`.
    fn ray(&self, origin: (f32, f32), k: usize, open: bool, above: Option<&Above<'_>>) -> Vec3 {
        let level = self.level;
        let dir = self.dirs[k];
        let from = along(origin, dir, level.start);
        let straight = || {
            if open {
                (Vec3::default(), 1.0)
            } else {
                march_along(self.scene, self.field, from, dir, level.end - level.start)
            }
        };
        let Some(&Above {
            level: up,
            light,
            around,
        }) = above
        else {
            let (near, through) = straight();
            return near + self.ambient * through;
        };
        if self.merge == Merge::Plain {
            let (near, through) = straight();
            if through <= 0.0 {
                return near;
            }
            let far = around.iter().fold(Vec3::default(), |acc, &(q, wt)| {
                acc + light[q * up.stored() + k] * wt
            });
            return near + far * through;
        }
        around.iter().fold(Vec3::default(), |acc, &(q, wt)| {
            if wt <= 0.0 {
                return acc;
            }
            let beyond = light[q * up.stored() + k];
            if open {
                return acc + beyond * wt;
            }
            // to where rays 4k … 4k+3 of probe q start
            let to = along(up.probe_centre(q), dir, level.end);
            let (near, through) = march(self.scene, self.field, from, to);
            acc + (near + beyond * through) * wt
        })
    }
}

/// The part of the ray `a + d·t`, `t` in `[0, len]`, that lies inside a `w × h` rectangle.
/// `inv` is `1 / d` per axis.
fn clip(
    a: (f32, f32),
    d: (f32, f32),
    inv: (f32, f32),
    len: f32,
    size: (f32, f32),
) -> Option<(f32, f32)> {
    let (mut t0, mut t1) = (0.0f32, len);
    for (p, v, inv, size) in [(a.0, d.0, inv.0, size.0), (a.1, d.1, inv.1, size.1)] {
        if v == 0.0 {
            if p < 0.0 || p >= size {
                return None;
            }
        } else {
            let (near, far) = (-p * inv, (size - p) * inv);
            t0 = t0.max(near.min(far));
            t1 = t1.min(near.max(far));
        }
    }
    (t0 < t1).then_some((t0, t1))
}

/// Marches from `a` to `b`. Returns the light gathered on the way and the transmittance left for
/// whatever lies beyond. Outside the scene is empty space.
///
/// Matter is crossed cell by cell with the exact length of the path in each cell, so the transfer
/// equation is solved exactly for cells of constant `χ` and `S`; empty space is crossed in jumps
/// the distance field allows.
fn march(scene: &Scene, field: &[f32], a: (f32, f32), b: (f32, f32)) -> (Vec3, f32) {
    let len = (b.0 - a.0).hypot(b.1 - a.1);
    // also false when a point is not a number
    if !(len > 0.0 && len.is_finite()) {
        return (Vec3::default(), 1.0);
    }
    let d = ((b.0 - a.0) / len, (b.1 - a.1) / len);
    march_along(scene, field, a, d, len)
}

/// [`march`] from `a` for `len` along the unit vector `d`.
fn march_along(
    scene: &Scene,
    field: &[f32],
    a: (f32, f32),
    d: (f32, f32),
    len: f32,
) -> (Vec3, f32) {
    let mut light = Vec3::default();
    let mut through = 1.0;
    let (w, h) = (scene.width as i32, scene.height as i32);
    let inv = (1.0 / d.0, 1.0 / d.1);
    let Some((mut t, t1)) = clip(a, d, inv, len, (w as f32, h as f32)) else {
        return (light, through);
    };
    // The far edge of cell `c` on one axis, as a distance along the ray.
    let edge = |c: i32, p: f32, v: f32, inv: f32| {
        if v > 0.0 {
            ((c + 1) as f32 - p) * inv
        } else if v < 0.0 {
            (c as f32 - p) * inv
        } else {
            f32::INFINITY
        }
    };
    'jump: loop {
        // The cell just ahead of `t`: half a thousandth in, so a point on an edge counts as the
        // cell it is entering.
        let ahead = (t + 5e-4).min(t1);
        let mut cx = ((a.0 + d.0 * ahead).floor() as i32).clamp(0, w - 1);
        let mut cy = ((a.1 + d.1 * ahead).floor() as i32).clamp(0, h - 1);
        loop {
            let i = cy as usize * w as usize + cx as usize;
            let skip = field[i] * CHAMFER_SAFE - CELL_SLACK;
            if skip > MIN_JUMP {
                t += skip;
                if t >= t1 {
                    return (light, through);
                }
                continue 'jump;
            }
            let (tx, ty) = (edge(cx, a.0, d.0, inv.0), edge(cy, a.1, d.1, inv.1));
            let exit = tx.min(ty).min(t1);
            let cell = scene.cells[i];
            if cell.absorption > 0.0 && exit > t {
                let absorbed = 1.0 - (-cell.absorption * (exit - t)).exp();
                light = light + cell.source * (absorbed * through);
                through *= 1.0 - absorbed;
                if through < BLOCKED {
                    return (light, 0.0);
                }
            }
            if exit >= t1 {
                return (light, through);
            }
            t = t.max(exit);
            if tx <= ty {
                cx += if d.0 > 0.0 { 1 } else { -1 };
            }
            if ty <= tx {
                cy += if d.1 > 0.0 { 1 } else { -1 };
            }
            if cx < 0 || cy < 0 || cx >= w || cy >= h {
                return (light, through);
            }
        }
    }
}

/// Distance in pixels from each cell centre to the nearest absorbing cell centre (chamfer
/// 1/√2, two passes), written to `d`. Never less than the true distance, at most 8.24 % more.
fn distance_field(scene: &Scene, d: &mut Vec<f32>) {
    let (w, h) = (scene.width as usize, scene.height as usize);
    let far = (w + h) as f32 * 2.0;
    d.clear();
    d.extend(
        scene
            .cells
            .iter()
            .map(|c| if c.absorption > 0.0 { 0.0 } else { far }),
    );
    let diag = std::f32::consts::SQRT_2;
    let mut relax = |i: usize, j: usize, cost: f32| {
        let v = d[j] + cost;
        if v < d[i] {
            d[i] = v;
        }
    };
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            if x > 0 {
                relax(i, i - 1, 1.0);
            }
            if y > 0 {
                relax(i, i - w, 1.0);
                if x > 0 {
                    relax(i, i - w - 1, diag);
                }
                if x + 1 < w {
                    relax(i, i - w + 1, diag);
                }
            }
        }
    }
    for y in (0..h).rev() {
        for x in (0..w).rev() {
            let i = y * w + x;
            if x + 1 < w {
                relax(i, i + 1, 1.0);
            }
            if y + 1 < h {
                relax(i, i + w, 1.0);
                if x + 1 < w {
                    relax(i, i + w + 1, diag);
                }
                if x > 0 {
                    relax(i, i + w - 1, diag);
                }
            }
        }
    }
}

/// Fills `out[n] = f(n)`, one contiguous chunk per thread, at most `most` of them (0: one per
/// core); a small `out` gets fewer threads, or none.
fn par_fill<T: Send>(most: usize, out: &mut [T], f: impl Fn(usize) -> T + Sync) {
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    let most = if most == 0 { cores } else { most.min(cores) };
    fill_on(most.min(out.len() / PER_THREAD).max(1), out, f);
}

/// [`par_fill`] on `threads` threads.
fn fill_on<T: Send>(threads: usize, out: &mut [T], f: impl Fn(usize) -> T + Sync) {
    // One core (a browser's wasm has no threads at all): run here, spawn nothing.
    if threads == 1 {
        for (i, v) in out.iter_mut().enumerate() {
            *v = f(i);
        }
        return;
    }
    let chunk = out.len().div_ceil(threads).max(1);
    std::thread::scope(|s| {
        for (ci, part) in out.chunks_mut(chunk).enumerate() {
            let f = &f;
            s.spawn(move || {
                for (i, v) in part.iter_mut().enumerate() {
                    *v = f(ci * chunk + i);
                }
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_thread_and_many_fill_the_same() {
        let f = |n: usize| n * 3 + 1;
        let (mut a, mut b, mut c) = (vec![0; 1000], vec![0; 1000], vec![0; 1000]);
        fill_on(1, &mut a, f);
        fill_on(4, &mut b, f);
        fill_on(7, &mut c, f);
        assert_eq!(a, b);
        assert_eq!(a, c);
        assert_eq!(a[999], 2998);
    }

    #[test]
    fn solving_on_one_thread_or_many_gives_the_same_light() {
        let s = lamp();
        for c in [Cascades::default(), FIXED] {
            let one = solve_on(1, &s, &c);
            assert_eq!(one, solve_on(5, &s, &c));
            assert_eq!(one, solve_on(0, &s, &c));
            assert!(one.iter().any(|v| v.x > 0.1), "and it is not all dark");
        }
    }

    const N: u32 = 64;
    const WARM: Vec3 = vec3(1.0, 0.6, 0.3);

    fn at(light: &[Vec3], x: u32, y: u32) -> Vec3 {
        light[(y * N + x) as usize]
    }

    fn lamp() -> Scene {
        let mut s = Scene::new(N, N);
        s.fill_disc(12.0, 32.0, 4.0, Cell::light(WARM));
        s
    }

    #[test]
    fn empty_scene_is_dark() {
        let light = solve(&Scene::new(N, N), &Cascades::default());
        assert_eq!(light.len(), (N * N) as usize);
        assert!(light.iter().all(|c| *c == Vec3::default()));
    }

    #[test]
    fn zero_sized_scene_gives_no_pixels() {
        assert!(solve(&Scene::new(0, 10), &Cascades::default()).is_empty());
        assert!(solve(&Scene::new(10, 0), &Cascades::default()).is_empty());
    }

    #[test]
    fn inside_an_opaque_light_the_mean_intensity_is_its_colour() {
        let light = solve(&lamp(), &Cascades::default());
        let c = at(&light, 12, 32);
        assert!((c - WARM).len() < 1e-3, "{c:?}");
    }

    #[test]
    fn light_falls_off_with_distance() {
        let light = solve(&lamp(), &Cascades::default());
        let mut last = f32::MAX;
        for x in [20, 26, 34, 44, 58] {
            let v = at(&light, x, 32).x;
            assert!(v > 0.0 && v < last, "x {x}: {v} after {last}");
            last = v;
        }
    }

    #[test]
    fn matches_brute_force_in_open_space() {
        let scene = lamp();
        let fast = solve(&scene, &Cascades::default());
        let slow = reference(&scene, 1024);
        let (mut err, mut total) = (0.0, 0.0);
        for y in 0..N {
            for x in 0..N {
                let d = (x as f32 + 0.5 - 12.0).hypot(y as f32 + 0.5 - 32.0);
                if d > 8.0 {
                    err += (at(&fast, x, y).x - at(&slow, x, y).x).abs();
                    total += at(&slow, x, y).x;
                }
            }
        }
        assert!(err / total < 0.08, "mean relative error {}", err / total);
    }

    #[test]
    fn a_wall_casts_a_shadow() {
        let open = solve(&lamp(), &Cascades::default());
        let mut walled = lamp();
        walled.fill_rect(28.0, 20.0, 32.0, 44.0, Cell::wall());
        let shaded = solve(&walled, &Cascades::default());
        let behind = at(&shaded, 44, 32).x;
        assert!(behind < 0.15 * at(&open, 44, 32).x, "{behind}");
        // past the wall's end most of the light gets through
        assert!(at(&shaded, 44, 2).x > 0.5 * at(&open, 44, 2).x);
        // in between, the lamp is partly hidden: a soft edge
        let edge = at(&shaded, 44, 6).x;
        assert!(
            edge > 0.2 * at(&open, 44, 6).x && edge < 0.8 * at(&open, 44, 6).x,
            "{edge}"
        );
        // brute force agrees, in the full shadow and in the soft edge
        let slow = reference(&walled, 1024);
        assert!((behind - at(&slow, 44, 32).x).abs() < 0.1 * at(&open, 44, 32).x);
        assert!((edge - at(&slow, 44, 6).x).abs() < 0.15 * at(&open, 44, 6).x);
    }

    #[test]
    fn the_face_towards_a_light_is_lit_and_the_far_face_is_not() {
        let mut s = lamp();
        s.fill_rect(28.0, 20.0, 32.0, 44.0, Cell::wall());
        let light = solve(&s, &Cascades::default());
        // the empty pixels touching the wall: in front of it, inside it (nothing gets in), behind it
        assert!(at(&light, 27, 32).x > 0.05);
        assert!(at(&light, 29, 32).x < 1e-4);
        assert!(at(&light, 32, 32).x < 1e-4);
    }

    #[test]
    fn glow_dims_less_than_a_wall() {
        let open = at(&solve(&lamp(), &Cascades::default()), 44, 32).x;
        let behind = |cell| {
            let mut s = lamp();
            s.fill_rect(28.0, 20.0, 32.0, 44.0, cell);
            at(&solve(&s, &Cascades::default()), 44, 32).x
        };
        let wall = behind(Cell::wall());
        let haze = behind(Cell::glow(vec3(0.0, 0.0, 0.0), 0.2));
        assert!(wall < haze && haze < open, "{wall} {haze} {open}");
    }

    #[test]
    fn glow_shines_in_its_own_colour() {
        let mut s = Scene::new(N, N);
        s.fill_disc(32.0, 32.0, 8.0, Cell::glow(vec3(0.0, 1.0, 0.0), 0.3));
        let c = at(&solve(&s, &Cascades::default()), 32, 32);
        assert!(c.y > 0.3 && c.x == 0.0 && c.z == 0.0, "{c:?}");
    }

    #[test]
    fn coarser_probes_still_light_the_scene() {
        let cascades = Cascades {
            spacing: 2,
            ..Cascades::default()
        };
        let coarse = solve(&lamp(), &cascades);
        let fine = solve(&lamp(), &Cascades::default());
        let (a, b) = (at(&coarse, 30, 32).x, at(&fine, 30, 32).x);
        assert!((a - b).abs() < 0.2 * b, "{a} vs {b}");
    }

    #[test]
    fn cascade_count_covers_the_diagonal() {
        let c = Cascades::default();
        for (w, h) in [(1, 1), (64, 64), (300, 20), (1080, 2400)] {
            let n = c.count(w, h);
            let diagonal = (w as f32).hypot(h as f32);
            assert!(interval_start(c.interval, n) >= diagonal, "{w}x{h}: {n}");
            assert!(
                n == 1 || interval_start(c.interval, n - 1) < diagonal,
                "{w}x{h}: {n}"
            );
        }
    }

    #[test]
    fn broken_settings_fall_back_to_working_ones() {
        let broken = Cascades {
            spacing: 0,
            directions: 0,
            interval: -1.0,
            ambient: vec3(f32::NAN, -1.0, f32::INFINITY),
            ..Cascades::default()
        };
        let light = solve(&lamp(), &broken);
        assert!(light.iter().all(|c| c.x.is_finite() && c.y.is_finite()));
        assert!(at(&light, 30, 32).x > 0.0);
    }

    #[test]
    fn the_picture_shows_the_light_and_dark_walls() {
        let mut s = lamp();
        s.fill_rect(28.0, 20.0, 32.0, 44.0, Cell::wall());
        let light = solve(&s, &Cascades::default());
        let px = picture(&s, &light, 1.0);
        assert_eq!(px.len(), (N * N * 3) as usize);
        let red = |x: u32, y: u32| px[((y * N + x) * 3) as usize];
        assert!(red(12, 32) > 200, "the lamp");
        assert!(
            red(20, 32) > red(44, 32),
            "open space is brighter than the shadow"
        );
        assert!(
            red(28, 32) > red(31, 32),
            "the wall's lit face is brighter than its far face"
        );
        // a short light buffer does not panic
        assert_eq!(picture(&s, &[], 1.0).len(), (N * N * 3) as usize);
    }

    /// Mean of `|a − b|` over the mean of `b`, red channel.
    fn error(a: &[Vec3], b: &[Vec3]) -> f32 {
        let diff: f32 = a.iter().zip(b).map(|(a, b)| (a.x - b.x).abs()).sum();
        diff / b.iter().map(|b| b.x).sum::<f32>()
    }

    const FIXED: Cascades = Cascades {
        spacing: 1,
        directions: 4,
        interval: 1.0,
        merge: Merge::Bilinear,
        ambient: vec3(0.0, 0.0, 0.0),
    };

    #[test]
    fn the_edge_pixels_are_as_right_as_the_middle() {
        // 21 px, an odd size: without probes beyond the edge the first and last columns take
        // their far light from probes further in and come out 13 % too bright.
        let mut s = Scene::new(21, 21);
        s.fill_disc(10.5, 10.5, 2.0, Cell::light(WARM));
        let slow = reference(&s, 2048);
        for cascades in [Cascades::default(), FIXED] {
            let light = solve(&s, &cascades);
            for x in [0, 1, 2, 18, 19, 20] {
                for i in [10 * 21 + x, x * 21 + 10] {
                    let (got, want) = (light[i].x, slow[i].x);
                    assert!((got - want).abs() < 0.08 * want, "{i}: {got} {want}");
                }
            }
        }
    }

    #[test]
    fn a_ray_crosses_matter_by_the_exact_length_of_its_path() {
        let mut s = Scene::new(40, 20);
        let green = vec3(0.0, 2.0, 0.0);
        s.fill_rect(10.0, 0.0, 20.0, 20.0, Cell::glow(green, 0.1));
        let mut field = Vec::new();
        distance_field(&s, &mut field);
        // straight through 10 px of it; starting outside the scene changes nothing
        for from in [(2.0, 7.3), (-30.0, 7.3)] {
            let (light, through) = march(&s, &field, from, (38.0, 7.3));
            assert!((through - (-1.0f32).exp()).abs() < 1e-5, "{through}");
            assert!((light.y - 2.0 * (1.0 - (-1.0f32).exp())).abs() < 1e-5);
        }
        // at 45 degrees the path inside is √2 longer
        let (_, through) = march(&s, &field, (5.3, 2.0), (20.3, 17.0));
        assert!(
            (through - (-std::f32::consts::SQRT_2).exp()).abs() < 1e-4,
            "{through}"
        );
        // a ray that stops inside counts only the part it crossed
        let (_, through) = march(&s, &field, (2.0, 7.3), (14.5, 7.3));
        assert!((through - (-0.45f32).exp()).abs() < 1e-5, "{through}");
        // a ray that misses the scene, and one of no length
        assert_eq!(march(&s, &field, (-5.0, -5.0), (50.0, -1.0)).1, 1.0);
        assert_eq!(march(&s, &field, (15.0, 5.0), (15.0, 5.0)).1, 1.0);
        assert_eq!(march(&s, &field, (f32::NAN, 5.0), (15.0, 5.0)).1, 1.0);
    }

    #[test]
    fn the_bilinear_fix_stops_light_leaking_through_a_thin_wall() {
        let mut s = lamp();
        s.fill_rect(30.0, 0.0, 31.0, 64.0, Cell::wall());
        let behind = |light: &[Vec3]| (34..64).map(|x| at(light, x, 32).x).sum::<f32>() / 30.0;
        let plain = behind(&solve(&s, &Cascades::default()));
        let fixed = behind(&solve(&s, &FIXED));
        assert!(
            plain > 1e-3,
            "a wall of one pixel leaks without the fix: {plain}"
        );
        assert!(fixed < 1e-6, "and does not with it: {fixed}");
    }

    #[test]
    fn the_bilinear_fix_is_closer_to_brute_force() {
        let mut s = lamp();
        s.fill_rect(28.0, 20.0, 32.0, 44.0, Cell::wall());
        let slow = reference(&s, 1024);
        let plain = error(&solve(&s, &Cascades::default()), &slow);
        let fixed = error(&solve(&s, &FIXED), &slow);
        assert!(
            fixed < 0.75 * plain && fixed < 0.06,
            "{fixed} against {plain}"
        );
    }

    #[test]
    fn ambient_light_fills_the_open_and_stays_out_of_a_closed_room() {
        let sky = vec3(0.2, 0.4, 0.8);
        for merge in [Merge::Plain, Merge::Bilinear] {
            let cascades = Cascades {
                ambient: sky,
                merge,
                ..Cascades::default()
            };
            let open = solve(&Scene::new(N, N), &cascades);
            assert!(open.iter().all(|c| (*c - sky).len() < 1e-4), "{merge:?}");
            // a room with walls 4 px thick, and a block: half the sky is hidden beside it
            let mut s = Scene::new(N, N);
            s.fill_rect(4.0, 20.0, 28.0, 44.0, Cell::wall());
            s.fill_rect(8.0, 24.0, 24.0, 40.0, Cell::EMPTY);
            s.fill_rect(40.0, 0.0, 44.0, 64.0, Cell::wall());
            let light = solve(&s, &cascades);
            assert!(at(&light, 16, 32).z < 1e-4, "{merge:?} in the room");
            let beside = at(&light, 45, 32).z / sky.z;
            assert!(
                (0.35..0.6).contains(&beside),
                "{merge:?} beside the wall {beside}"
            );
            assert!(at(&light, 60, 32).z > at(&light, 45, 32).z);
        }
    }

    #[test]
    fn a_solver_kept_between_solves_gives_what_a_fresh_one_does() {
        let mut solver = Solver::new();
        let mut walled = lamp();
        walled.fill_rect(28.0, 20.0, 32.0, 44.0, Cell::wall());
        let coarse = Cascades {
            spacing: 2,
            ..Cascades::default()
        };
        let small = {
            let mut s = Scene::new(9, 5);
            s.set(4, 2, Cell::light(WARM));
            s
        };
        for (scene, cascades) in [
            (&walled, Cascades::default()),
            (&small, FIXED),
            (&walled, coarse),
            (&Scene::new(0, 3), FIXED),
            (&walled, FIXED),
        ] {
            assert_eq!(solver.solve(scene, &cascades), solve(scene, &cascades));
        }
    }

    #[test]
    fn a_cleared_scene_is_empty_and_keeps_its_size() {
        let mut s = lamp();
        s.clear();
        assert_eq!(s, Scene::new(N, N));
    }

    #[test]
    fn shapes_of_any_size_fill_only_the_scene() {
        let mut s = Scene::new(8, 6);
        s.fill_disc(4.0, 3.0, 1e9, Cell::wall());
        assert!(s.cells.iter().all(|c| *c == Cell::wall()));
        s.fill_rect(-1e9, 2.0, 1e9, 3.0, Cell::EMPTY);
        assert_eq!(s.cells.iter().filter(|c| **c == Cell::EMPTY).count(), 8);
        s.fill_rect(f32::NAN, 0.0, 3.0, 3.0, Cell::EMPTY);
        s.fill_disc(f32::NAN, 1.0, 2.0, Cell::EMPTY);
        s.fill_disc(1.0, 1.0, f32::INFINITY, Cell::glow(WARM, 0.1));
        assert_eq!(s.cell(7, 5), Cell::glow(WARM, 0.1));
        // a disc of half a pixel around a cell centre is that cell
        let mut one = Scene::new(8, 6);
        one.fill_disc(2.5, 3.5, 0.4, Cell::wall());
        assert_eq!(one.cells.iter().filter(|c| **c != Cell::EMPTY).count(), 1);
        assert_eq!(one.cell(2, 3), Cell::wall());
    }

    #[test]
    fn cells_outside_the_scene_are_ignored() {
        let mut s = Scene::new(4, 4);
        s.set(9, 9, Cell::wall());
        assert_eq!(s.cell(9, 9), Cell::EMPTY);
        s.fill_disc(-10.0, -10.0, 2.0, Cell::wall());
        assert!(s.cells.iter().all(|c| *c == Cell::EMPTY));
    }

    #[test]
    fn distance_field_is_never_shorter_than_the_true_distance() {
        let mut s = Scene::new(N, N);
        s.set(10, 20, Cell::wall());
        let mut d = Vec::new();
        distance_field(&s, &mut d);
        for y in 0..N {
            for x in 0..N {
                let truth = (x as f32 - 10.0).hypot(y as f32 - 20.0);
                let got = d[(y * N + x) as usize];
                assert!(
                    got >= truth - 1e-4 && got <= truth * 1.0825 + 1e-4,
                    "({x},{y}) {got} {truth}"
                );
            }
        }
    }
}

/// The README's examples, run as tests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
