// The generated typed catalogue. Do not edit: `just typed` writes it from the catalogue.

/// A background generator, one variant per catalogued shader: pick one instead of naming it by a string.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Generator {
    #[doc = "Synthwave sun over a perspective grid"]
    NeonGrid,
    #[doc = "Ten stacked sine curves glowing on nothing, made to lay over anything"]
    GlowWaves,
    #[doc = "Hex cells with expanding energy rings"]
    HexPulse,
    #[doc = "Traces with data pulses running along them"]
    Circuit,
    #[doc = "Sweeping radar with blips and corner brackets"]
    HudRadar,
    #[doc = "Displaced colour bands and RGB tearing"]
    DataCorrupt,
    #[doc = "Yellow washing into red, vertical streaks, dark skyline"]
    KvGlitch,
    #[doc = "Red key-art field, yellow slashes, datamosh blocks, magenta decay"]
    PhantomLiberty,
    #[doc = "Five-layer skyline in haze, neon signs, a flying car, wet street with ripples"]
    NeonCity,
    #[doc = "Orange smog, searchlights, billboards and a spinner over a rainy megacity"]
    BrCity,
    #[doc = "Street-level canyon of neon signs, wet road, umbrellas and steam"]
    BrStreet,
    #[doc = "Stepped ziggurat glowing through smog with searchlights"]
    BrTyrell,
    #[doc = "Smoggy orange sky over smokestacks venting flame"]
    BrOffWorld,
    #[doc = "A scanning iris with a breathing pupil and data read-outs"]
    BrEye,
    #[doc = "Rolling cel-shaded waves with foam, glints and a little sailboat"]
    GhSea,
    #[doc = "Fuzzy black dust bunnies bouncing in a warm room"]
    GhSoot,
    #[doc = "A lit train gliding over a still moonlit sea"]
    GhNightTrain,
    #[doc = "3D cel-shaded sky island with castle, giant tree and ink outlines"]
    GhLaputa,
    #[doc = "3D cel-shaded round capsule ship on a green island by the sea"]
    GhPod,
    #[doc = "Rolling hills with wind-swept grass, flowers, a lone tree and cumulus"]
    GhMeadow,
    #[doc = "Clean cel-shaded billowing clouds in three depths with drifting birds"]
    GhClouds,
    #[doc = "Mossy trunks, scalloped canopies, god rays, mist and fireflies"]
    GhForest,
    #[doc = "A low sun over layered mountains and a glittering lake"]
    GhSunset,
    #[doc = "A lamp and a bus sign in the rain, puddle ripples and wet road glow"]
    GhRainStop,
    #[doc = "Warm paper lanterns drifting up over a dark river"]
    GhLanterns,
    #[doc = "Gusts rolling over a golden field under big clouds"]
    GhWheat,
    #[doc = "A lit cabin, chimney smoke, pines and soft snowfall at dusk"]
    GhSnowCabin,
    #[doc = "A blossoming branch with petals drifting on the breeze"]
    GhSakura,
    #[doc = "An endless dive into the seahorse valley, smooth-coloured, looping"]
    MandelbrotZoom,
    #[doc = "A twelve-fold geometric tunnel opening onto a white core"]
    DmtBreakthrough,
    #[doc = "Folded lattices of neon light, endlessly unfolding"]
    DmtMachineElves,
    #[doc = "The overlapping-circle lattice, breathing and slowly turning"]
    DmtFlowerOfLife,
    #[doc = "Thirteen circles joined by every line, rotating in light"]
    DmtMetatron,
    #[doc = "Interlocking triangles inside lotus petals, a gate and a bindu"]
    DmtSriYantra,
    #[doc = "Two counter-rotating tetrahedra in 3D, a star tetrahedron"]
    DmtMerkaba,
    #[doc = "A cube nested in an octahedron inside a sphere, all turning"]
    DmtPlatonic,
    #[doc = "Seven layers of counter-turning petals around a glowing seed"]
    DmtLotusMandala,
    #[doc = "A seated figure in layered auras, with a spine and seven chakras"]
    DmtEnergyBody,
    #[doc = "A radiant eye: fractal iris, halo contours and rays"]
    DmtThirdEye,
    #[doc = "Six-fold mirrored Julia set, orbit-trapped in neon"]
    DmtJuliaMandala,
    #[doc = "Circle-inversion fractal: tangent circles within circles"]
    DmtApollonian,
    #[doc = "Nested triangle holes, folded to infinity and slowly turning"]
    DmtSierpinski,
    #[doc = "Golden-angle seed spiral, as in a sunflower"]
    DmtPhyllotaxis,
    #[doc = "Ten spheres joined by twenty-two paths"]
    DmtTreeOfLife,
    #[doc = "Seven petalled wheels on a braided central channel"]
    DmtChakraWheels,
    #[doc = "A standing figure seen through skin: skeleton, organs, nerves and aura"]
    DmtSacredMirror,
    #[doc = "A web of jewel-eyes, each reflecting all the others"]
    DmtIndrasNet,
    #[doc = "Striped retro sun, dithered sky, glittering sea and gulls"]
    PxOcean,
    #[doc = "Three parallax skyline layers, blinking windows, moon and neon rain"]
    PxCity,
    #[doc = "Scrolling pine layers at dawn with mist and fireflies"]
    PxForest,
    #[doc = "Starfield, ringed planet, a ship firing at aliens"]
    PxSpace,
    #[doc = "Brick walls, tiles, flickering torch light, a knight and slimes"]
    PxDungeon,
    #[doc = "Night camp: pixel flames, sparks, tent and pines in warm light"]
    PxCampfire,
    #[doc = "Cosy lit houses, smoke, mountains and layered snowfall"]
    PxSnow,
    #[doc = "Caustics, light shafts, swaying weed, fish and bubbles"]
    PxReef,
    #[doc = "Soft tonal blobs drifting over a surface, like Material You wallpapers"]
    M3Blobs,
    #[doc = "Ink ripples with a state-layer wash"]
    M3Ripple,
    #[doc = "Layered sine bands in primary tones"]
    M3Waves,
    #[doc = "Five elevation levels: shadow plus tonal overlay"]
    M3Elevation,
    #[doc = "Expressive shape morphing: circle, squircle, flower"]
    M3Morph,
    #[doc = "Wavy determinate progress with a stop indicator"]
    M3Stripes,
    #[doc = "Falling glyph columns with a bright head and fading tail"]
    DigitalRain,
    #[doc = "Rain wrapped into a tunnel of glyph walls"]
    MatrixHallway,
    #[doc = "Dense flickering glyph field with travelling brightness"]
    MatrixWall,
    #[doc = "Palette colours as bars, drifting sideways"]
    Bars,
    #[doc = "Text, prompt and a blinking cursor: a source for the effects below"]
    TerminalScene,
    #[doc = "SMPTE-style colour bars"]
    TestPattern,
    #[doc = "Analogue static with a rolling bar"]
    TvSnow,
    #[doc = "Scrolling hills, clouds, bricks, ? blocks, a pipe, coins and a running hero"]
    Platformer,
    #[doc = "Parallax brick caverns lit by flickering torches"]
    MetroidCave,
    #[doc = "Gothic arches, stained glass and moon shafts"]
    CastleHall,
    #[doc = "Four parallax ridge layers under stars and a moon"]
    PixelMountains,
    #[doc = "Heart, coin, key, mushroom, ghost and sword sprites bobbing in a row"]
    PixelItems,
    #[doc = "Stars streaming past in a hyperspace tunnel"]
    Starfield,
    #[doc = "Rotating arms of dust and stars"]
    Galaxy,
    #[doc = "Rockets bursting into fading sparks"]
    Fireworks,
    #[doc = "Classic sine-sum demoscene plasma"]
    Plasma,
    #[doc = "Rippling light networks on a pool floor"]
    Caustics,
    #[doc = "Layered waves under a moon path"]
    Ocean,
    #[doc = "Curtains of light over a night sky"]
    Aurora,
    #[doc = "Parallax flakes drifting down"]
    Snow,
    #[doc = "Metaballs rising and merging"]
    LavaLamp,
    #[doc = "Flame body with sparks floating up"]
    Embers,
    #[doc = "Moiré rings from moving emitters"]
    Interference,
    #[doc = "Slowly flowing palette gradient"]
    GradientFlow,
    #[doc = "A roaming light cone over a dark floor"]
    Spotlight,
    #[doc = "Domain-warped noise plumes"]
    Smoke,
    #[doc = "Striped sun, mountains and a racing grid"]
    Synthwave,
    #[doc = "Bokeh city lights behind a rain-streaked window"]
    RainGlass,
    #[doc = "Flickering rounded tubes with a halo"]
    NeonSigns,
    #[doc = "Four drifting colour blobs blended smoothly"]
    M3Mesh,
    #[doc = "A dot matrix swelling in rings"]
    M3Dots,
    #[doc = "A rotating, morphing loading indicator"]
    M3Loader,
    #[doc = "Rounded equaliser bars in tonal steps"]
    M3Bars,
    #[doc = "Three parallax layers of falling code"]
    MatrixDepth,
    #[doc = "Lissajous trace on a phosphor graticule"]
    Oscilloscope,
    #[doc = "Chunky mosaic blocks in the eight classic colours"]
    Teletext,
    #[doc = "Layered silhouettes drifting past at dusk"]
    ForestParallax,
    #[doc = "Banded water and a broken sun reflection"]
    PixelSea,
    #[doc = "Clouds, hills, bricks and floating ? blocks"]
    MarioSky,
    #[doc = "A marching grid of two-frame sprites"]
    Invaders,
    #[doc = "Moving cells with glowing borders"]
    Voronoi,
    #[doc = "Drifting fractal clouds"]
    Clouds,
    #[doc = "Flying down a patterned tube"]
    Tunnel,
    #[doc = "Blobs that merge and split"]
    Metaballs,
    #[doc = "Fractal with an orbiting parameter"]
    Julia,
    #[doc = "Forked bolts and sky flashes"]
    Lightning,
    #[doc = "Expanding ripples"]
    RainDrops,
    #[doc = "Layered glowing waves"]
    SineWaves,
    #[doc = "Sweep with afterglow and fading blips"]
    PhosphorRadar,
    #[doc = "Blue 80×25 screen with a dialog and blinking cursor"]
    VgaText,
    #[doc = "Blue screen, light border, blinking cursor"]
    C64Screen,
    #[doc = "Red/cyan border stripes while the screen paints in"]
    ZxLoading,
    #[doc = "SMPTE test card"]
    SmpteBars,
    #[doc = "Meshing gears of alternating spin"]
    GtGears,
    #[doc = "Flying through layers of falling runes"]
    GtInsideMatrix,
    #[doc = "Domain-warped noise, tonal colours"]
    GtNoiseFlow,
    #[doc = "Falling flakes with crystal arms and a snowflake in each top corner, behind the interface"]
    WinterSnowBack,
    #[doc = "Flying through endless walls of falling code"]
    MatrixFlight,
    #[doc = "A skyline of towers in three layers with blinking aircraft lights, a moon, comets and flyers"]
    CyberpunkNightCity,
    #[doc = "The same city in cyan with a yellow accent"]
    CyberpunkNightCityCyan,
    #[doc = "The same city under rain and low cloud"]
    CyberpunkNightCityRain,
    #[doc = "A slit sun, a neon ridge and a rolling perspective grid"]
    SynthwaveScene,
    #[doc = "Crimson, dark and pale petals and streams of them blowing behind the interface"]
    ExpeditionPetalsBack,
    #[doc = "The same petals on the light look"]
    ExpeditionPetalsBackLight,
    #[doc = "Red and blossom-white petals drifting behind the interface"]
    LunarPetalsBack,
    #[doc = "A raymarched volume of cloud and light that goes from day to night"]
    CelestialSky,
    #[doc = "Dunes, haze and the suns and moons of the hour"]
    DuneDesert,
    #[doc = "Flat colour, thin ink lines, pen hatching and stipple: mesas, spires, a flock and a huge moon"]
    MoebiusDesert,
    #[doc = "The same desert under a glowing moon and stars"]
    MoebiusDesertNight,
    #[doc = "The same desert under a storm: dark cloud, rain and lightning"]
    MoebiusDesertStorm,
    #[doc = "Pen and ink: windmills on green hills, thatched cottages, drifting clouds and a glider"]
    GhibliValley,
    #[doc = "The valley under the moon, with glowing windows"]
    GhibliValleyNight,
    #[doc = "Towers of giant fungus in fog, glowing mushrooms and an Ohmu with blue eyes"]
    GhibliJungle,
    #[doc = "The valley under a rain cloud"]
    GhibliValleyRain,
    #[doc = "A rainy night city of towers and traffic lights, raymarched, with flying spinners"]
    BladeCity,
    #[doc = "The same city on a dry night"]
    BladeCityClear,
    #[doc = "A metal city at night: towers in three layers, skyways with traffic, searchlights and hexagon plating, with a red car that changes into a robot every thirty seconds"]
    TurboCity,
    #[doc = "Silky red lines flow along the roof, belt and sill of the car, unite into the profile of a racing circuit, rise to its plan with a light racing round it and flow away again"]
    MissionSLines,
    #[doc = "The same lines on the light look"]
    MissionSLinesLight,
    #[doc = "A fleet above a fiery planet: star destroyers, X-wings, a Death Star charging its superlaser, explosions, and a jump to hyperspace"]
    JediBattle,
    #[doc = "The same battle in green kyber, with the Resistance ships"]
    JediBattleResistance,
    #[doc = "A pixel-art sky: stars at night, a sun by day, blocky clouds and the weather"]
    MarioPixelSky,
    #[doc = "The same sky at night, with stars"]
    MarioPixelSkyNight,
    #[doc = "The same sky under rain"]
    MarioPixelSkyRain,
    #[doc = "A blocky sky: square sun and moon, stars and square clouds, with the weather"]
    McSky,
    #[doc = "The same sky at night"]
    McSkyNight,
    #[doc = "The same sky under rain"]
    McSkyRain,
}

impl Generator {
    /// Every one, in catalogue order.
    pub const ALL: [Self; 148] = [
        Self::NeonGrid,
        Self::GlowWaves,
        Self::HexPulse,
        Self::Circuit,
        Self::HudRadar,
        Self::DataCorrupt,
        Self::KvGlitch,
        Self::PhantomLiberty,
        Self::NeonCity,
        Self::BrCity,
        Self::BrStreet,
        Self::BrTyrell,
        Self::BrOffWorld,
        Self::BrEye,
        Self::GhSea,
        Self::GhSoot,
        Self::GhNightTrain,
        Self::GhLaputa,
        Self::GhPod,
        Self::GhMeadow,
        Self::GhClouds,
        Self::GhForest,
        Self::GhSunset,
        Self::GhRainStop,
        Self::GhLanterns,
        Self::GhWheat,
        Self::GhSnowCabin,
        Self::GhSakura,
        Self::MandelbrotZoom,
        Self::DmtBreakthrough,
        Self::DmtMachineElves,
        Self::DmtFlowerOfLife,
        Self::DmtMetatron,
        Self::DmtSriYantra,
        Self::DmtMerkaba,
        Self::DmtPlatonic,
        Self::DmtLotusMandala,
        Self::DmtEnergyBody,
        Self::DmtThirdEye,
        Self::DmtJuliaMandala,
        Self::DmtApollonian,
        Self::DmtSierpinski,
        Self::DmtPhyllotaxis,
        Self::DmtTreeOfLife,
        Self::DmtChakraWheels,
        Self::DmtSacredMirror,
        Self::DmtIndrasNet,
        Self::PxOcean,
        Self::PxCity,
        Self::PxForest,
        Self::PxSpace,
        Self::PxDungeon,
        Self::PxCampfire,
        Self::PxSnow,
        Self::PxReef,
        Self::M3Blobs,
        Self::M3Ripple,
        Self::M3Waves,
        Self::M3Elevation,
        Self::M3Morph,
        Self::M3Stripes,
        Self::DigitalRain,
        Self::MatrixHallway,
        Self::MatrixWall,
        Self::Bars,
        Self::TerminalScene,
        Self::TestPattern,
        Self::TvSnow,
        Self::Platformer,
        Self::MetroidCave,
        Self::CastleHall,
        Self::PixelMountains,
        Self::PixelItems,
        Self::Starfield,
        Self::Galaxy,
        Self::Fireworks,
        Self::Plasma,
        Self::Caustics,
        Self::Ocean,
        Self::Aurora,
        Self::Snow,
        Self::LavaLamp,
        Self::Embers,
        Self::Interference,
        Self::GradientFlow,
        Self::Spotlight,
        Self::Smoke,
        Self::Synthwave,
        Self::RainGlass,
        Self::NeonSigns,
        Self::M3Mesh,
        Self::M3Dots,
        Self::M3Loader,
        Self::M3Bars,
        Self::MatrixDepth,
        Self::Oscilloscope,
        Self::Teletext,
        Self::ForestParallax,
        Self::PixelSea,
        Self::MarioSky,
        Self::Invaders,
        Self::Voronoi,
        Self::Clouds,
        Self::Tunnel,
        Self::Metaballs,
        Self::Julia,
        Self::Lightning,
        Self::RainDrops,
        Self::SineWaves,
        Self::PhosphorRadar,
        Self::VgaText,
        Self::C64Screen,
        Self::ZxLoading,
        Self::SmpteBars,
        Self::GtGears,
        Self::GtInsideMatrix,
        Self::GtNoiseFlow,
        Self::WinterSnowBack,
        Self::MatrixFlight,
        Self::CyberpunkNightCity,
        Self::CyberpunkNightCityCyan,
        Self::CyberpunkNightCityRain,
        Self::SynthwaveScene,
        Self::ExpeditionPetalsBack,
        Self::ExpeditionPetalsBackLight,
        Self::LunarPetalsBack,
        Self::CelestialSky,
        Self::DuneDesert,
        Self::MoebiusDesert,
        Self::MoebiusDesertNight,
        Self::MoebiusDesertStorm,
        Self::GhibliValley,
        Self::GhibliValleyNight,
        Self::GhibliJungle,
        Self::GhibliValleyRain,
        Self::BladeCity,
        Self::BladeCityClear,
        Self::TurboCity,
        Self::MissionSLines,
        Self::MissionSLinesLight,
        Self::JediBattle,
        Self::JediBattleResistance,
        Self::MarioPixelSky,
        Self::MarioPixelSkyNight,
        Self::MarioPixelSkyRain,
        Self::McSky,
        Self::McSkyNight,
        Self::McSkyRain,
    ];

    /// The id the catalogue and chains name it by.
    #[must_use]
    pub const fn id(self) -> &'static str {
        GENERATOR_IDS[self as usize]
    }
}

const GENERATOR_IDS: [&str; 148] = [
        "neon_grid",
        "glow_waves",
        "hex_pulse",
        "circuit",
        "hud_radar",
        "data_corrupt",
        "kv_glitch",
        "phantom_liberty",
        "neon_city",
        "br_city",
        "br_street",
        "br_tyrell",
        "br_off_world",
        "br_eye",
        "gh_sea",
        "gh_soot",
        "gh_night_train",
        "gh_laputa",
        "gh_pod",
        "gh_meadow",
        "gh_clouds",
        "gh_forest",
        "gh_sunset",
        "gh_rain_stop",
        "gh_lanterns",
        "gh_wheat",
        "gh_snow_cabin",
        "gh_sakura",
        "mandelbrot_zoom",
        "dmt_breakthrough",
        "dmt_machine_elves",
        "dmt_flower_of_life",
        "dmt_metatron",
        "dmt_sri_yantra",
        "dmt_merkaba",
        "dmt_platonic",
        "dmt_lotus_mandala",
        "dmt_energy_body",
        "dmt_third_eye",
        "dmt_julia_mandala",
        "dmt_apollonian",
        "dmt_sierpinski",
        "dmt_phyllotaxis",
        "dmt_tree_of_life",
        "dmt_chakra_wheels",
        "dmt_sacred_mirror",
        "dmt_indras_net",
        "px_ocean",
        "px_city",
        "px_forest",
        "px_space",
        "px_dungeon",
        "px_campfire",
        "px_snow",
        "px_reef",
        "m3_blobs",
        "m3_ripple",
        "m3_waves",
        "m3_elevation",
        "m3_morph",
        "m3_stripes",
        "digital_rain",
        "matrix_hallway",
        "matrix_wall",
        "bars",
        "terminal_scene",
        "test_pattern",
        "tv_snow",
        "platformer",
        "metroid_cave",
        "castle_hall",
        "pixel_mountains",
        "pixel_items",
        "starfield",
        "galaxy",
        "fireworks",
        "plasma",
        "caustics",
        "ocean",
        "aurora",
        "snow",
        "lava_lamp",
        "embers",
        "interference",
        "gradient_flow",
        "spotlight",
        "smoke",
        "synthwave",
        "rain_glass",
        "neon_signs",
        "m3_mesh",
        "m3_dots",
        "m3_loader",
        "m3_bars",
        "matrix_depth",
        "oscilloscope",
        "teletext",
        "forest_parallax",
        "pixel_sea",
        "mario_sky",
        "invaders",
        "voronoi",
        "clouds",
        "tunnel",
        "metaballs",
        "julia",
        "lightning",
        "rain_drops",
        "sine_waves",
        "phosphor_radar",
        "vga_text",
        "c64_screen",
        "zx_loading",
        "smpte_bars",
        "gt_gears",
        "gt_inside_matrix",
        "gt_noise_flow",
        "winter_snow_back",
        "matrix_flight",
        "cyberpunk_night_city",
        "cyberpunk_night_city_cyan",
        "cyberpunk_night_city_rain",
        "synthwave_scene",
        "expedition_petals_back",
        "expedition_petals_back_light",
        "lunar_petals_back",
        "celestial_sky",
        "dune_desert",
        "moebius_desert",
        "moebius_desert_night",
        "moebius_desert_storm",
        "ghibli_valley",
        "ghibli_valley_night",
        "ghibli_jungle",
        "ghibli_valley_rain",
        "blade_city",
        "blade_city_clear",
        "turbo_city",
        "mission_s_lines",
        "mission_s_lines_light",
        "jedi_battle",
        "jedi_battle_resistance",
        "mario_pixel_sky",
        "mario_pixel_sky_night",
        "mario_pixel_sky_rain",
        "mc_sky",
        "mc_sky_night",
        "mc_sky_rain",
];

/// A post effect, one variant per catalogued shader: pick one instead of naming it by a string.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Effect {
    #[doc = "Three layers of slanted rain that refract the picture"]
    BrRain,
    #[doc = "Teal shadows, orange highlights, halation around lights"]
    BrGrade,
    #[doc = "Horizontal blue streaks from bright lights"]
    BrAnamorphic,
    #[doc = "Rippled reflection of the picture in a rain-soaked street"]
    BrWet,
    #[doc = "Drifting haze that glows around the bright parts"]
    BrSmog,
    #[doc = "Sweeping beams from below the horizon"]
    BrSearchlights,
    #[doc = "Paper grain, soft colour and ink lines on the edges"]
    GhPainted,
    #[doc = "Warm bloom and lifted, blue-ish shadows"]
    GhDream,
    #[doc = "Wobbly edges, colour bleed, pooled pigment and paper fibres"]
    GhWatercolor,
    #[doc = "Sunbeams streaming in from the upper left"]
    GhGodrays,
    #[doc = "Blossom petals tumbling over the picture"]
    GhPetals,
    #[doc = "Slanted rain streaks with a cool, damp grade"]
    GhRain,
    #[doc = "Widescreen bars, warm highlights, teal shadows, halation and grain"]
    GhCinema,
    #[doc = "Mirrors the picture into a turning six-fold symmetry"]
    DmtKaleidoscope,
    #[doc = "The image swells and ebbs with a prismatic colour split"]
    DmtBreath,
    #[doc = "Spectral echoes trail every bright shape"]
    DmtTracers,
    #[doc = "Outlines every edge in drifting rainbow light and a soft halo"]
    DmtAura,
    #[doc = "Slow domain-warped flow, as if the picture were underwater"]
    DmtLiquid,
    #[doc = "A glowing flower-of-life lattice laid over the picture"]
    DmtSacredOverlay,
    #[doc = "Colours slide round the wheel, with boosted saturation"]
    DmtHueFlow,
    #[doc = "Dark outline on the pixel grid where a bright shape meets a darker one"]
    PxOutline,
    #[doc = "A few colour levels per channel with ordered dither"]
    PxPosterize,
    #[doc = "Maps brightness onto the theme's colours as a dithered 4-step ramp"]
    PxDuotone,
    #[doc = "Turns any frame into green phosphor with rain over it"]
    MatrixVision,
    #[doc = "Curvature, scanlines, shadow mask, bloom, vignette, flicker"]
    Crt,
    #[doc = "Mono phosphor tube in the palette colour with glow and persistence streaks"]
    Phosphor,
    #[doc = "Tracking noise, line jitter, chroma bleed and tape grain"]
    Vhs,
    #[doc = "LCD RGB stripes and pixel gaps"]
    Tft,
    #[doc = "Mixes analogue snow over the frame"]
    StaticNoise,
    #[doc = "Blocky low-resolution look"]
    Pixelate,
    #[doc = "Four green shades with ordered dither"]
    Gameboy,
    #[doc = "Snaps to a fixed 16-colour console palette with dither"]
    Pico16,
    #[doc = "Wide additive glow from bright areas"]
    Bloom,
    #[doc = "Block displacement, RGB split and flicker"]
    Glitch,
    #[doc = "Radial colour fringing"]
    Chromatic,
    #[doc = "Sobel outline glowing in the accent colour"]
    NeonEdges,
    #[doc = "Bands of light that rise through the picture, bending with noise and brightest in bright areas"]
    EnergyRise,
    #[doc = "Ordered dither between background and foreground"]
    Dither,
    #[doc = "Inverts colours"]
    Negative,
    #[doc = "Surface-tint wash and soft vignette like an M3 modal scrim"]
    M3Scrim,
    #[doc = "Rippling refraction"]
    WaterWarp,
    #[doc = "Rising shimmer"]
    HeatHaze,
    #[doc = "Six-fold mirror"]
    Kaleidoscope,
    #[doc = "Cyan projection: scan bands, jitter and fresnel edge"]
    Hologram,
    #[doc = "Glass-like blur with a tonal tint"]
    M3Blur,
    #[doc = "Monochrome phosphor from any source"]
    MatrixTint,
    #[doc = "Dot, line, then the picture swells open, on a loop"]
    CrtBoot,
    #[doc = "Slipping vertical hold and a bright bar"]
    RollBar,
    #[doc = "Print dots sized by brightness"]
    Halftone,
    #[doc = "Brightness mapped to character-like cells"]
    AsciiArt,
    #[doc = "Cyan, magenta, white and black with dithering"]
    Cga,
    #[doc = "Darkened corners"]
    Vignette,
    #[doc = "Animated grain"]
    FilmGrain,
    #[doc = "Warm monochrome"]
    Sepia,
    #[doc = "Few tone levels per channel"]
    Posterize,
    #[doc = "Curved amber-phosphor tube with scanlines and halo"]
    AmberMonitor,
    #[doc = "Long-persistence green glow and mild flicker"]
    GreenPhosphor,
    #[doc = "Black ink on a warm 1-bit paper screen"]
    PaperWhite,
    #[doc = "Aperture-grille stripes, damper wires and a bright tube"]
    Trinitron,
    #[doc = "Staggered RGB triads like a colour TV"]
    ShadowMask,
    #[doc = "Round dots on a dark grid"]
    DotMatrix,
    #[doc = "Only the outlines, drawn as bright phosphor lines"]
    VectorGlow,
    #[doc = "The 16 colours, dithered, inside a light-blue border"]
    C64,
    #[doc = "Six colours with artifact fringes"]
    AppleIi,
    #[doc = "Two colours per 8×8 attribute block"]
    ZxSpectrum,
    #[doc = "16-colour EGA palette with ordered dither"]
    Ega,
    #[doc = "Chroma smear and dot crawl"]
    CompositeNtsc,
    #[doc = "VCR tracking band with noise and shift"]
    AnalogTracking,
    #[doc = "A colourful wobble that settles every few seconds"]
    CrtDegauss,
    #[doc = "Warped glass, scanlines and a teal tint"]
    GtRetroTerminal,
    #[doc = "The same curved tube with the tint removed"]
    GtBetterCrt,
    #[doc = "Beam-shaped scanlines, RGB mask, curvature, bloom"]
    GtCrtLottes,
    #[doc = "Fringing, ghosting, grille, flicker, noise, vignette"]
    GtInGameCrt,
    #[doc = "Twitchy channel split and a perceptual (Oklab) glow"]
    GtGlowRgb,
    #[doc = "Fractal noise wobble with chromatic aberration"]
    GtDrunkard,
    #[doc = "A loop that calm-waits, then tears the picture"]
    GtGlitchy,
    #[doc = "Sun rays through the dark parts of the screen"]
    GtUnderwater,
    #[doc = "A field of tumbling cubes behind the text"]
    GtCubes,
    #[doc = "Glowing embers drifting up past the text"]
    GtSparks,
    #[doc = "Wisps rising from every glyph"]
    GtSmoke,
    #[doc = "Slow colour-cycling lava blobs in the background"]
    GtLava,
    #[doc = "A diagonal gradient where the screen is dark"]
    GtGradientBg,
    #[doc = "The same, slowly cycling through three colours"]
    GtAnimatedGradient,
    #[doc = "Big flakes drifting in front and a frosted rim"]
    WinterSnowFront,
    #[doc = "Scanlines, phosphor flicker, a rolling refresh bar, static and a curved vignette in phosphor green"]
    RetroCrtGreen,
    #[doc = "The same CRT in amber phosphor"]
    RetroCrtAmber,
    #[doc = "Jumping fine grain, lamp flicker, scratches, dust and a vignette: white light on the dark look"]
    NoirFilm,
    #[doc = "The same film on a light page: it turns to ink"]
    NoirFilmPaper,
    #[doc = "Rune rain in front of the interface, bright heads and fading tails"]
    MatrixRainFront,
    #[doc = "The mid layer of falling runes, dimmer and slower than the front"]
    MatrixRainMid,
    #[doc = "A wave of code that sweeps the screen now and then"]
    MatrixSurge,
    #[doc = "Rows slide sideways and break into code, then settle"]
    MatrixGlitch,
    #[doc = "Whatever is on screen is read out as a grid of code, cell by cell"]
    MatrixScreenGlitch,
    #[doc = "Cyan and magenta scan lines, flicker and a glitch band over everything"]
    CyberpunkScan,
    #[doc = "Rows tear sideways and ghost in hot red and cool cyan, on a five second beat"]
    CyberpunkGlitchTitle,
    #[doc = "Blocks of the interface break up with hot and cool ghosts"]
    CyberpunkComponentGlitch,
    #[doc = "Tape noise, tracking lines and pink and cyan edges"]
    SynthwaveTape,
    #[doc = "A soft pink and cyan vignette, a warm light leak and a faint anamorphic streak"]
    SynthwaveFilter,
    #[doc = "Code rains down and turns the screen from pink to blue and back"]
    SynthwaveSurge,
    #[doc = "Letters flicker into code and settle, in blue metal"]
    SynthwaveHackerTitle,
    #[doc = "Slices of the screen turn to code, blue then pink"]
    SynthwaveScreenGlitch,
    #[doc = "A few big petals and a thin stream drifting in front, with a gust now and then"]
    ExpeditionPetalsFront,
    #[doc = "Whatever is on screen crumbles into petals and blows away, then returns"]
    ExpeditionGommage,
    #[doc = "Big petals and a ribbon of them in front, with a gust now and then"]
    LunarPetalsFront,
    #[doc = "The screen turns to petals and gold, and blows away"]
    LunarGommage,
    #[doc = "Clouds drifting over the picture, lit by the hour"]
    CelestialClouds,
    #[doc = "Gusts of sand streaming across the picture"]
    DuneSand,
    #[doc = "The picture shears and fills with sand in a storm that comes and goes"]
    DuneStorm,
    #[doc = "The grain of the paper and a few seeds drifting up, all in ink"]
    MoebiusPaper,
    #[doc = "Pen-drawn rain streaks over the picture"]
    MoebiusRain,
    #[doc = "Pen-drawn snow drifting over the picture"]
    MoebiusSnow,
    #[doc = "The grain of the paper and seeds on the wind, or glowing spores in the jungle"]
    GhibliPaper,
    #[doc = "Glowing spores of the Toxic Jungle"]
    GhibliSpores,
    #[doc = "A holographic HUD grid, a rolling line, phosphor tint, mains flicker and glitch slices"]
    BladeHud,
    #[doc = "The letters shear and jitter in strips, then settle in warm light"]
    BladeTitle,
    #[doc = "Strips of the screen shear sideways with hot and cool ghosts"]
    BladeScreen,
    #[doc = "Cards break into plates that turn and slide about, seams lit and electricity arcing, every eight seconds"]
    TurboScreen,
    #[doc = "Cards are burned away by a running light, tile by tile, and drawn again in lines"]
    MissionScreen,
    #[doc = "Each letter is drawn by its own laser line, catches a gloss, stays a while and burns away"]
    MissionTitle,
    #[doc = "A thin holo scan band and a few ships flying in front of the interface, in red kyber"]
    JediFrontRed,
    #[doc = "The same, in green kyber with the Resistance ships"]
    JediFrontGreen,
    #[doc = "Letters flicker in as a hologram, then turn to gold"]
    JediTitle,
    #[doc = "The picture is projected as a scan-lined blue hologram"]
    JediHologram,
    #[doc = "Blocky clouds and the weather drifting in front of a scene"]
    MarioPixelClouds,
    #[doc = "Mario runs along the ground in front of the picture, in pixels"]
    MarioRunner,
    #[doc = "Square clouds and the weather over a picture"]
    McClouds,
    #[doc = "Grass and dirt blocks along the bottom of the picture"]
    McGround,
}

impl Effect {
    /// Every one, in catalogue order.
    pub const ALL: [Self; 127] = [
        Self::BrRain,
        Self::BrGrade,
        Self::BrAnamorphic,
        Self::BrWet,
        Self::BrSmog,
        Self::BrSearchlights,
        Self::GhPainted,
        Self::GhDream,
        Self::GhWatercolor,
        Self::GhGodrays,
        Self::GhPetals,
        Self::GhRain,
        Self::GhCinema,
        Self::DmtKaleidoscope,
        Self::DmtBreath,
        Self::DmtTracers,
        Self::DmtAura,
        Self::DmtLiquid,
        Self::DmtSacredOverlay,
        Self::DmtHueFlow,
        Self::PxOutline,
        Self::PxPosterize,
        Self::PxDuotone,
        Self::MatrixVision,
        Self::Crt,
        Self::Phosphor,
        Self::Vhs,
        Self::Tft,
        Self::StaticNoise,
        Self::Pixelate,
        Self::Gameboy,
        Self::Pico16,
        Self::Bloom,
        Self::Glitch,
        Self::Chromatic,
        Self::NeonEdges,
        Self::EnergyRise,
        Self::Dither,
        Self::Negative,
        Self::M3Scrim,
        Self::WaterWarp,
        Self::HeatHaze,
        Self::Kaleidoscope,
        Self::Hologram,
        Self::M3Blur,
        Self::MatrixTint,
        Self::CrtBoot,
        Self::RollBar,
        Self::Halftone,
        Self::AsciiArt,
        Self::Cga,
        Self::Vignette,
        Self::FilmGrain,
        Self::Sepia,
        Self::Posterize,
        Self::AmberMonitor,
        Self::GreenPhosphor,
        Self::PaperWhite,
        Self::Trinitron,
        Self::ShadowMask,
        Self::DotMatrix,
        Self::VectorGlow,
        Self::C64,
        Self::AppleIi,
        Self::ZxSpectrum,
        Self::Ega,
        Self::CompositeNtsc,
        Self::AnalogTracking,
        Self::CrtDegauss,
        Self::GtRetroTerminal,
        Self::GtBetterCrt,
        Self::GtCrtLottes,
        Self::GtInGameCrt,
        Self::GtGlowRgb,
        Self::GtDrunkard,
        Self::GtGlitchy,
        Self::GtUnderwater,
        Self::GtCubes,
        Self::GtSparks,
        Self::GtSmoke,
        Self::GtLava,
        Self::GtGradientBg,
        Self::GtAnimatedGradient,
        Self::WinterSnowFront,
        Self::RetroCrtGreen,
        Self::RetroCrtAmber,
        Self::NoirFilm,
        Self::NoirFilmPaper,
        Self::MatrixRainFront,
        Self::MatrixRainMid,
        Self::MatrixSurge,
        Self::MatrixGlitch,
        Self::MatrixScreenGlitch,
        Self::CyberpunkScan,
        Self::CyberpunkGlitchTitle,
        Self::CyberpunkComponentGlitch,
        Self::SynthwaveTape,
        Self::SynthwaveFilter,
        Self::SynthwaveSurge,
        Self::SynthwaveHackerTitle,
        Self::SynthwaveScreenGlitch,
        Self::ExpeditionPetalsFront,
        Self::ExpeditionGommage,
        Self::LunarPetalsFront,
        Self::LunarGommage,
        Self::CelestialClouds,
        Self::DuneSand,
        Self::DuneStorm,
        Self::MoebiusPaper,
        Self::MoebiusRain,
        Self::MoebiusSnow,
        Self::GhibliPaper,
        Self::GhibliSpores,
        Self::BladeHud,
        Self::BladeTitle,
        Self::BladeScreen,
        Self::TurboScreen,
        Self::MissionScreen,
        Self::MissionTitle,
        Self::JediFrontRed,
        Self::JediFrontGreen,
        Self::JediTitle,
        Self::JediHologram,
        Self::MarioPixelClouds,
        Self::MarioRunner,
        Self::McClouds,
        Self::McGround,
    ];

    /// The id the catalogue and chains name it by.
    #[must_use]
    pub const fn id(self) -> &'static str {
        EFFECT_IDS[self as usize]
    }
}

const EFFECT_IDS: [&str; 127] = [
        "br_rain",
        "br_grade",
        "br_anamorphic",
        "br_wet",
        "br_smog",
        "br_searchlights",
        "gh_painted",
        "gh_dream",
        "gh_watercolor",
        "gh_godrays",
        "gh_petals",
        "gh_rain",
        "gh_cinema",
        "dmt_kaleidoscope",
        "dmt_breath",
        "dmt_tracers",
        "dmt_aura",
        "dmt_liquid",
        "dmt_sacred_overlay",
        "dmt_hue_flow",
        "px_outline",
        "px_posterize",
        "px_duotone",
        "matrix_vision",
        "crt",
        "phosphor",
        "vhs",
        "tft",
        "static_noise",
        "pixelate",
        "gameboy",
        "pico16",
        "bloom",
        "glitch",
        "chromatic",
        "neon_edges",
        "energy_rise",
        "dither",
        "negative",
        "m3_scrim",
        "water_warp",
        "heat_haze",
        "kaleidoscope",
        "hologram",
        "m3_blur",
        "matrix_tint",
        "crt_boot",
        "roll_bar",
        "halftone",
        "ascii_art",
        "cga",
        "vignette",
        "film_grain",
        "sepia",
        "posterize",
        "amber_monitor",
        "green_phosphor",
        "paper_white",
        "trinitron",
        "shadow_mask",
        "dot_matrix",
        "vector_glow",
        "c64",
        "apple_ii",
        "zx_spectrum",
        "ega",
        "composite_ntsc",
        "analog_tracking",
        "crt_degauss",
        "gt_retro_terminal",
        "gt_better_crt",
        "gt_crt_lottes",
        "gt_in_game_crt",
        "gt_glow_rgb",
        "gt_drunkard",
        "gt_glitchy",
        "gt_underwater",
        "gt_cubes",
        "gt_sparks",
        "gt_smoke",
        "gt_lava",
        "gt_gradient_bg",
        "gt_animated_gradient",
        "winter_snow_front",
        "retro_crt_green",
        "retro_crt_amber",
        "noir_film",
        "noir_film_paper",
        "matrix_rain_front",
        "matrix_rain_mid",
        "matrix_surge",
        "matrix_glitch",
        "matrix_screen_glitch",
        "cyberpunk_scan",
        "cyberpunk_glitch_title",
        "cyberpunk_component_glitch",
        "synthwave_tape",
        "synthwave_filter",
        "synthwave_surge",
        "synthwave_hacker_title",
        "synthwave_screen_glitch",
        "expedition_petals_front",
        "expedition_gommage",
        "lunar_petals_front",
        "lunar_gommage",
        "celestial_clouds",
        "dune_sand",
        "dune_storm",
        "moebius_paper",
        "moebius_rain",
        "moebius_snow",
        "ghibli_paper",
        "ghibli_spores",
        "blade_hud",
        "blade_title",
        "blade_screen",
        "turbo_screen",
        "mission_screen",
        "mission_title",
        "jedi_front_red",
        "jedi_front_green",
        "jedi_title",
        "jedi_hologram",
        "mario_pixel_clouds",
        "mario_runner",
        "mc_clouds",
        "mc_ground",
];
