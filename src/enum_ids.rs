// The generated shader enums. Do not edit: `just enums` writes it from the catalogue.

/// A background generator, one variant per catalogued shader: pick one instead of naming it by a string.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Generator {
    #[doc = "Synthwave sun over a perspective grid"]
    #[cfg(feature = "cyberpunk")]
        NeonGrid,
    #[doc = "Ten stacked sine curves glowing on nothing, made to lay over anything"]
    #[cfg(feature = "cyberpunk")]
        GlowWaves,
    #[doc = "Hex cells with expanding energy rings"]
    #[cfg(feature = "cyberpunk")]
        HexPulse,
    #[doc = "Traces with data pulses running along them"]
    #[cfg(feature = "cyberpunk")]
        Circuit,
    #[doc = "Sweeping radar with blips and corner brackets"]
    #[cfg(feature = "cyberpunk")]
        HudRadar,
    #[doc = "Displaced colour bands and RGB tearing"]
    #[cfg(feature = "cyberpunk")]
        DataCorrupt,
    #[doc = "Yellow washing into red, vertical streaks, dark skyline"]
    #[cfg(feature = "cyberpunk")]
        KvGlitch,
    #[doc = "Red key-art field, yellow slashes, datamosh blocks, magenta decay"]
    #[cfg(feature = "cyberpunk")]
        PhantomLiberty,
    #[doc = "Five-layer skyline in haze, neon signs, a flying car, wet street with ripples"]
    #[cfg(feature = "cyberpunk")]
        NeonCity,
    #[doc = "Orange smog, searchlights, billboards and a spinner over a rainy megacity"]
    #[cfg(feature = "cyberpunk")]
        BrCity,
    #[doc = "Street-level canyon of neon signs, wet road, umbrellas and steam"]
    #[cfg(feature = "cyberpunk")]
        BrStreet,
    #[doc = "Stepped ziggurat glowing through smog with searchlights"]
    #[cfg(feature = "cyberpunk")]
        BrTyrell,
    #[doc = "Smoggy orange sky over smokestacks venting flame"]
    #[cfg(feature = "cyberpunk")]
        BrOffWorld,
    #[doc = "A scanning iris with a breathing pupil and data read-outs"]
    #[cfg(feature = "cyberpunk")]
        BrEye,
    #[doc = "Rolling cel-shaded waves with foam, glints and a little sailboat"]
    #[cfg(feature = "ghibli")]
        GhSea,
    #[doc = "Fuzzy black dust bunnies bouncing in a warm room"]
    #[cfg(feature = "ghibli")]
        GhSoot,
    #[doc = "A lit train gliding over a still moonlit sea"]
    #[cfg(feature = "ghibli")]
        GhNightTrain,
    #[doc = "3D cel-shaded sky island with castle, giant tree and ink outlines"]
    #[cfg(feature = "ghibli")]
        GhLaputa,
    #[doc = "3D cel-shaded round capsule ship on a green island by the sea"]
    #[cfg(feature = "ghibli")]
        GhPod,
    #[doc = "Rolling hills with wind-swept grass, flowers, a lone tree and cumulus"]
    #[cfg(feature = "ghibli")]
        GhMeadow,
    #[doc = "Clean cel-shaded billowing clouds in three depths with drifting birds"]
    #[cfg(feature = "ghibli")]
        GhClouds,
    #[doc = "Mossy trunks, scalloped canopies, god rays, mist and fireflies"]
    #[cfg(feature = "ghibli")]
        GhForest,
    #[doc = "A low sun over layered mountains and a glittering lake"]
    #[cfg(feature = "ghibli")]
        GhSunset,
    #[doc = "A lamp and a bus sign in the rain, puddle ripples and wet road glow"]
    #[cfg(feature = "ghibli")]
        GhRainStop,
    #[doc = "Warm paper lanterns drifting up over a dark river"]
    #[cfg(feature = "ghibli")]
        GhLanterns,
    #[doc = "Gusts rolling over a golden field under big clouds"]
    #[cfg(feature = "ghibli")]
        GhWheat,
    #[doc = "A lit cabin, chimney smoke, pines and soft snowfall at dusk"]
    #[cfg(feature = "ghibli")]
        GhSnowCabin,
    #[doc = "A blossoming branch with petals drifting on the breeze"]
    #[cfg(feature = "ghibli")]
        GhSakura,
    #[doc = "An endless dive into the seahorse valley, smooth-coloured, looping"]
    #[cfg(feature = "nature")]
        MandelbrotZoom,
    #[doc = "A twelve-fold geometric tunnel opening onto a white core"]
    #[cfg(feature = "dmt")]
        DmtBreakthrough,
    #[doc = "Folded lattices of neon light, endlessly unfolding"]
    #[cfg(feature = "dmt")]
        DmtMachineElves,
    #[doc = "The overlapping-circle lattice, breathing and slowly turning"]
    #[cfg(feature = "dmt")]
        DmtFlowerOfLife,
    #[doc = "Thirteen circles joined by every line, rotating in light"]
    #[cfg(feature = "dmt")]
        DmtMetatron,
    #[doc = "Interlocking triangles inside lotus petals, a gate and a bindu"]
    #[cfg(feature = "dmt")]
        DmtSriYantra,
    #[doc = "Two counter-rotating tetrahedra in 3D, a star tetrahedron"]
    #[cfg(feature = "dmt")]
        DmtMerkaba,
    #[doc = "A cube nested in an octahedron inside a sphere, all turning"]
    #[cfg(feature = "dmt")]
        DmtPlatonic,
    #[doc = "Seven layers of counter-turning petals around a glowing seed"]
    #[cfg(feature = "dmt")]
        DmtLotusMandala,
    #[doc = "A seated figure in layered auras, with a spine and seven chakras"]
    #[cfg(feature = "dmt")]
        DmtEnergyBody,
    #[doc = "A radiant eye: fractal iris, halo contours and rays"]
    #[cfg(feature = "dmt")]
        DmtThirdEye,
    #[doc = "Six-fold mirrored Julia set, orbit-trapped in neon"]
    #[cfg(feature = "dmt")]
        DmtJuliaMandala,
    #[doc = "Circle-inversion fractal: tangent circles within circles"]
    #[cfg(feature = "dmt")]
        DmtApollonian,
    #[doc = "Nested triangle holes, folded to infinity and slowly turning"]
    #[cfg(feature = "dmt")]
        DmtSierpinski,
    #[doc = "Golden-angle seed spiral, as in a sunflower"]
    #[cfg(feature = "dmt")]
        DmtPhyllotaxis,
    #[doc = "Ten spheres joined by twenty-two paths"]
    #[cfg(feature = "dmt")]
        DmtTreeOfLife,
    #[doc = "Seven petalled wheels on a braided central channel"]
    #[cfg(feature = "dmt")]
        DmtChakraWheels,
    #[doc = "A standing figure seen through skin: skeleton, organs, nerves and aura"]
    #[cfg(feature = "dmt")]
        DmtSacredMirror,
    #[doc = "A web of jewel-eyes, each reflecting all the others"]
    #[cfg(feature = "dmt")]
        DmtIndrasNet,
    #[doc = "Striped retro sun, dithered sky, glittering sea and gulls"]
    #[cfg(feature = "pixel")]
        PxOcean,
    #[doc = "Three parallax skyline layers, blinking windows, moon and neon rain"]
    #[cfg(feature = "pixel")]
        PxCity,
    #[doc = "Scrolling pine layers at dawn with mist and fireflies"]
    #[cfg(feature = "pixel")]
        PxForest,
    #[doc = "Starfield, ringed planet, a ship firing at aliens"]
    #[cfg(feature = "pixel")]
        PxSpace,
    #[doc = "Brick walls, tiles, flickering torch light, a knight and slimes"]
    #[cfg(feature = "pixel")]
        PxDungeon,
    #[doc = "Night camp: pixel flames, sparks, tent and pines in warm light"]
    #[cfg(feature = "pixel")]
        PxCampfire,
    #[doc = "Cosy lit houses, smoke, mountains and layered snowfall"]
    #[cfg(feature = "pixel")]
        PxSnow,
    #[doc = "Caustics, light shafts, swaying weed, fish and bubbles"]
    #[cfg(feature = "pixel")]
        PxReef,
    #[doc = "Soft tonal blobs drifting over a surface, like Material You wallpapers"]
    #[cfg(feature = "material3")]
        M3Blobs,
    #[doc = "Ink ripples with a state-layer wash"]
    #[cfg(feature = "material3")]
        M3Ripple,
    #[doc = "Layered sine bands in primary tones"]
    #[cfg(feature = "material3")]
        M3Waves,
    #[doc = "Five elevation levels: shadow plus tonal overlay"]
    #[cfg(feature = "material3")]
        M3Elevation,
    #[doc = "Expressive shape morphing: circle, squircle, flower"]
    #[cfg(feature = "material3")]
        M3Morph,
    #[doc = "Wavy determinate progress with a stop indicator"]
    #[cfg(feature = "material3")]
        M3Stripes,
    #[doc = "Falling glyph columns with a bright head and fading tail"]
    #[cfg(feature = "matrix")]
        DigitalRain,
    #[doc = "Rain wrapped into a tunnel of glyph walls"]
    #[cfg(feature = "matrix")]
        MatrixHallway,
    #[doc = "Dense flickering glyph field with travelling brightness"]
    #[cfg(feature = "matrix")]
        MatrixWall,
    #[doc = "Palette colours as bars, drifting sideways"]
    #[cfg(feature = "retro")]
        Bars,
    #[doc = "Text, prompt and a blinking cursor: a source for the effects below"]
    #[cfg(feature = "retro")]
        TerminalScene,
    #[doc = "SMPTE-style colour bars"]
    #[cfg(feature = "retro")]
        TestPattern,
    #[doc = "Analogue static with a rolling bar"]
    #[cfg(feature = "retro")]
        TvSnow,
    #[doc = "Scrolling hills, clouds, bricks, ? blocks, a pipe, coins and a running hero"]
    #[cfg(feature = "pixel")]
        Platformer,
    #[doc = "Parallax brick caverns lit by flickering torches"]
    #[cfg(feature = "pixel")]
        MetroidCave,
    #[doc = "Gothic arches, stained glass and moon shafts"]
    #[cfg(feature = "pixel")]
        CastleHall,
    #[doc = "Four parallax ridge layers under stars and a moon"]
    #[cfg(feature = "pixel")]
        PixelMountains,
    #[doc = "Heart, coin, key, mushroom, ghost and sword sprites bobbing in a row"]
    #[cfg(feature = "pixel")]
        PixelItems,
    #[doc = "Stars streaming past in a hyperspace tunnel"]
    #[cfg(feature = "nature")]
        Starfield,
    #[doc = "Rotating arms of dust and stars"]
    #[cfg(feature = "nature")]
        Galaxy,
    #[doc = "Rockets bursting into fading sparks"]
    #[cfg(feature = "nature")]
        Fireworks,
    #[doc = "Classic sine-sum demoscene plasma"]
    #[cfg(feature = "nature")]
        Plasma,
    #[doc = "Rippling light networks on a pool floor"]
    #[cfg(feature = "nature")]
        Caustics,
    #[doc = "Layered waves under a moon path"]
    #[cfg(feature = "nature")]
        Ocean,
    #[doc = "Curtains of light over a night sky"]
    #[cfg(feature = "nature")]
        Aurora,
    #[doc = "Parallax flakes drifting down"]
    #[cfg(feature = "nature")]
        Snow,
    #[doc = "Metaballs rising and merging"]
    #[cfg(feature = "nature")]
        LavaLamp,
    #[doc = "Flame body with sparks floating up"]
    #[cfg(feature = "nature")]
        Embers,
    #[doc = "Moiré rings from moving emitters"]
    #[cfg(feature = "nature")]
        Interference,
    #[doc = "Slowly flowing palette gradient"]
    #[cfg(feature = "nature")]
        GradientFlow,
    #[doc = "A roaming light cone over a dark floor"]
    #[cfg(feature = "nature")]
        Spotlight,
    #[doc = "Domain-warped noise plumes"]
    #[cfg(feature = "nature")]
        Smoke,
    #[doc = "Striped sun, mountains and a racing grid"]
    #[cfg(feature = "cyberpunk")]
        Synthwave,
    #[doc = "Bokeh city lights behind a rain-streaked window"]
    #[cfg(feature = "cyberpunk")]
        RainGlass,
    #[doc = "Flickering rounded tubes with a halo"]
    #[cfg(feature = "cyberpunk")]
        NeonSigns,
    #[doc = "Four drifting colour blobs blended smoothly"]
    #[cfg(feature = "material3")]
        M3Mesh,
    #[doc = "A dot matrix swelling in rings"]
    #[cfg(feature = "material3")]
        M3Dots,
    #[doc = "A rotating, morphing loading indicator"]
    #[cfg(feature = "material3")]
        M3Loader,
    #[doc = "Rounded equaliser bars in tonal steps"]
    #[cfg(feature = "material3")]
        M3Bars,
    #[doc = "Three parallax layers of falling code"]
    #[cfg(feature = "matrix")]
        MatrixDepth,
    #[doc = "Lissajous trace on a phosphor graticule"]
    #[cfg(feature = "retro")]
        Oscilloscope,
    #[doc = "Chunky mosaic blocks in the eight classic colours"]
    #[cfg(feature = "retro")]
        Teletext,
    #[doc = "Layered silhouettes drifting past at dusk"]
    #[cfg(feature = "pixel")]
        ForestParallax,
    #[doc = "Banded water and a broken sun reflection"]
    #[cfg(feature = "pixel")]
        PixelSea,
    #[doc = "Clouds, hills, bricks and floating ? blocks"]
    #[cfg(feature = "pixel")]
        MarioSky,
    #[doc = "A marching grid of two-frame sprites"]
    #[cfg(feature = "pixel")]
        Invaders,
    #[doc = "Moving cells with glowing borders"]
    #[cfg(feature = "nature")]
        Voronoi,
    #[doc = "Drifting fractal clouds"]
    #[cfg(feature = "nature")]
        Clouds,
    #[doc = "Flying down a patterned tube"]
    #[cfg(feature = "nature")]
        Tunnel,
    #[doc = "Blobs that merge and split"]
    #[cfg(feature = "nature")]
        Metaballs,
    #[doc = "Fractal with an orbiting parameter"]
    #[cfg(feature = "nature")]
        Julia,
    #[doc = "Forked bolts and sky flashes"]
    #[cfg(feature = "nature")]
        Lightning,
    #[doc = "Expanding ripples"]
    #[cfg(feature = "nature")]
        RainDrops,
    #[doc = "Layered glowing waves"]
    #[cfg(feature = "nature")]
        SineWaves,
    #[doc = "Sweep with afterglow and fading blips"]
    #[cfg(feature = "retro")]
        PhosphorRadar,
    #[doc = "Blue 80×25 screen with a dialog and blinking cursor"]
    #[cfg(feature = "retro")]
        VgaText,
    #[doc = "Blue screen, light border, blinking cursor"]
    #[cfg(feature = "retro")]
        C64Screen,
    #[doc = "Red/cyan border stripes while the screen paints in"]
    #[cfg(feature = "retro")]
        ZxLoading,
    #[doc = "SMPTE test card"]
    #[cfg(feature = "retro")]
        SmpteBars,
    #[doc = "Meshing gears of alternating spin"]
    #[cfg(feature = "ghostty")]
        GtGears,
    #[doc = "Flying through layers of falling runes"]
    #[cfg(feature = "ghostty")]
        GtInsideMatrix,
    #[doc = "Domain-warped noise, tonal colours"]
    #[cfg(feature = "ghostty")]
        GtNoiseFlow,
    #[doc = "Falling flakes with crystal arms and a snowflake in each top corner, behind the interface"]
    #[cfg(feature = "nature")]
        WinterSnowBack,
    #[doc = "Flying through endless walls of falling code"]
    #[cfg(feature = "matrix")]
        MatrixFlight,
    #[doc = "A skyline of towers in three layers with blinking aircraft lights, a moon, comets and flyers"]
    #[cfg(feature = "cyberpunk")]
        CyberpunkNightCity,
    #[doc = "The same city in cyan with a yellow accent"]
    #[cfg(feature = "cyberpunk")]
        CyberpunkNightCityCyan,
    #[doc = "The same city under rain and low cloud"]
    #[cfg(feature = "cyberpunk")]
        CyberpunkNightCityRain,
    #[doc = "A slit sun, a neon ridge and a rolling perspective grid"]
    #[cfg(feature = "cyberpunk")]
        SynthwaveScene,
    #[doc = "Crimson, dark and pale petals and streams of them blowing behind the interface"]
    #[cfg(feature = "nature")]
        ExpeditionPetalsBack,
    #[doc = "The same petals on the light look"]
    #[cfg(feature = "nature")]
        ExpeditionPetalsBackLight,
    #[doc = "Red and blossom-white petals drifting behind the interface"]
    #[cfg(feature = "nature")]
        LunarPetalsBack,
    #[doc = "A raymarched volume of cloud and light that goes from day to night"]
    #[cfg(feature = "nature")]
        CelestialSky,
    #[doc = "Dunes, haze and the suns and moons of the hour"]
    #[cfg(feature = "nature")]
        DuneDesert,
    #[doc = "Flat colour, thin ink lines, pen hatching and stipple: mesas, spires, a flock and a huge moon"]
    #[cfg(feature = "ghibli")]
        MoebiusDesert,
    #[doc = "The same desert under a glowing moon and stars"]
    #[cfg(feature = "ghibli")]
        MoebiusDesertNight,
    #[doc = "The same desert under a storm: dark cloud, rain and lightning"]
    #[cfg(feature = "ghibli")]
        MoebiusDesertStorm,
    #[doc = "Pen and ink: windmills on green hills, thatched cottages, drifting clouds and a glider"]
    #[cfg(feature = "ghibli")]
        GhibliValley,
    #[doc = "The valley under the moon, with glowing windows"]
    #[cfg(feature = "ghibli")]
        GhibliValleyNight,
    #[doc = "Towers of giant fungus in fog, glowing mushrooms and an Ohmu with blue eyes"]
    #[cfg(feature = "ghibli")]
        GhibliJungle,
    #[doc = "The valley under a rain cloud"]
    #[cfg(feature = "ghibli")]
        GhibliValleyRain,
    #[doc = "A rainy night city of towers and traffic lights, raymarched, with flying spinners"]
    #[cfg(feature = "cyberpunk")]
        BladeCity,
    #[doc = "The same city on a dry night"]
    #[cfg(feature = "cyberpunk")]
        BladeCityClear,
    #[doc = "A metal city at night: towers in three layers, skyways with traffic, searchlights and hexagon plating, with a red car that changes into a robot every thirty seconds"]
    #[cfg(feature = "cyberpunk")]
        TurboCity,
    #[doc = "Silky red lines flow along the roof, belt and sill of the car, unite into the profile of a racing circuit, rise to its plan with a light racing round it and flow away again"]
    #[cfg(feature = "nature")]
        MissionSLines,
    #[doc = "The same lines on the light look"]
    #[cfg(feature = "nature")]
        MissionSLinesLight,
    #[doc = "A fleet above a fiery planet: star destroyers, X-wings, a Death Star charging its superlaser, explosions, and a jump to hyperspace"]
    #[cfg(feature = "nature")]
        JediBattle,
    #[doc = "The same battle in green kyber, with the Resistance ships"]
    #[cfg(feature = "nature")]
        JediBattleResistance,
    #[doc = "A pixel-art sky: stars at night, a sun by day, blocky clouds and the weather"]
    #[cfg(feature = "pixel")]
        MarioPixelSky,
    #[doc = "The same sky at night, with stars"]
    #[cfg(feature = "pixel")]
        MarioPixelSkyNight,
    #[doc = "The same sky under rain"]
    #[cfg(feature = "pixel")]
        MarioPixelSkyRain,
    #[doc = "A blocky sky: square sun and moon, stars and square clouds, with the weather"]
    #[cfg(feature = "pixel")]
        McSky,
    #[doc = "The same sky at night"]
    #[cfg(feature = "pixel")]
        McSkyNight,
    #[doc = "The same sky under rain"]
    #[cfg(feature = "pixel")]
        McSkyRain,
}

impl Generator {
    /// Every one, in catalogue order.
    pub const ALL: &[Self] = &[
        #[cfg(feature = "cyberpunk")]
        Self::NeonGrid,
        #[cfg(feature = "cyberpunk")]
        Self::GlowWaves,
        #[cfg(feature = "cyberpunk")]
        Self::HexPulse,
        #[cfg(feature = "cyberpunk")]
        Self::Circuit,
        #[cfg(feature = "cyberpunk")]
        Self::HudRadar,
        #[cfg(feature = "cyberpunk")]
        Self::DataCorrupt,
        #[cfg(feature = "cyberpunk")]
        Self::KvGlitch,
        #[cfg(feature = "cyberpunk")]
        Self::PhantomLiberty,
        #[cfg(feature = "cyberpunk")]
        Self::NeonCity,
        #[cfg(feature = "cyberpunk")]
        Self::BrCity,
        #[cfg(feature = "cyberpunk")]
        Self::BrStreet,
        #[cfg(feature = "cyberpunk")]
        Self::BrTyrell,
        #[cfg(feature = "cyberpunk")]
        Self::BrOffWorld,
        #[cfg(feature = "cyberpunk")]
        Self::BrEye,
        #[cfg(feature = "ghibli")]
        Self::GhSea,
        #[cfg(feature = "ghibli")]
        Self::GhSoot,
        #[cfg(feature = "ghibli")]
        Self::GhNightTrain,
        #[cfg(feature = "ghibli")]
        Self::GhLaputa,
        #[cfg(feature = "ghibli")]
        Self::GhPod,
        #[cfg(feature = "ghibli")]
        Self::GhMeadow,
        #[cfg(feature = "ghibli")]
        Self::GhClouds,
        #[cfg(feature = "ghibli")]
        Self::GhForest,
        #[cfg(feature = "ghibli")]
        Self::GhSunset,
        #[cfg(feature = "ghibli")]
        Self::GhRainStop,
        #[cfg(feature = "ghibli")]
        Self::GhLanterns,
        #[cfg(feature = "ghibli")]
        Self::GhWheat,
        #[cfg(feature = "ghibli")]
        Self::GhSnowCabin,
        #[cfg(feature = "ghibli")]
        Self::GhSakura,
        #[cfg(feature = "nature")]
        Self::MandelbrotZoom,
        #[cfg(feature = "dmt")]
        Self::DmtBreakthrough,
        #[cfg(feature = "dmt")]
        Self::DmtMachineElves,
        #[cfg(feature = "dmt")]
        Self::DmtFlowerOfLife,
        #[cfg(feature = "dmt")]
        Self::DmtMetatron,
        #[cfg(feature = "dmt")]
        Self::DmtSriYantra,
        #[cfg(feature = "dmt")]
        Self::DmtMerkaba,
        #[cfg(feature = "dmt")]
        Self::DmtPlatonic,
        #[cfg(feature = "dmt")]
        Self::DmtLotusMandala,
        #[cfg(feature = "dmt")]
        Self::DmtEnergyBody,
        #[cfg(feature = "dmt")]
        Self::DmtThirdEye,
        #[cfg(feature = "dmt")]
        Self::DmtJuliaMandala,
        #[cfg(feature = "dmt")]
        Self::DmtApollonian,
        #[cfg(feature = "dmt")]
        Self::DmtSierpinski,
        #[cfg(feature = "dmt")]
        Self::DmtPhyllotaxis,
        #[cfg(feature = "dmt")]
        Self::DmtTreeOfLife,
        #[cfg(feature = "dmt")]
        Self::DmtChakraWheels,
        #[cfg(feature = "dmt")]
        Self::DmtSacredMirror,
        #[cfg(feature = "dmt")]
        Self::DmtIndrasNet,
        #[cfg(feature = "pixel")]
        Self::PxOcean,
        #[cfg(feature = "pixel")]
        Self::PxCity,
        #[cfg(feature = "pixel")]
        Self::PxForest,
        #[cfg(feature = "pixel")]
        Self::PxSpace,
        #[cfg(feature = "pixel")]
        Self::PxDungeon,
        #[cfg(feature = "pixel")]
        Self::PxCampfire,
        #[cfg(feature = "pixel")]
        Self::PxSnow,
        #[cfg(feature = "pixel")]
        Self::PxReef,
        #[cfg(feature = "material3")]
        Self::M3Blobs,
        #[cfg(feature = "material3")]
        Self::M3Ripple,
        #[cfg(feature = "material3")]
        Self::M3Waves,
        #[cfg(feature = "material3")]
        Self::M3Elevation,
        #[cfg(feature = "material3")]
        Self::M3Morph,
        #[cfg(feature = "material3")]
        Self::M3Stripes,
        #[cfg(feature = "matrix")]
        Self::DigitalRain,
        #[cfg(feature = "matrix")]
        Self::MatrixHallway,
        #[cfg(feature = "matrix")]
        Self::MatrixWall,
        #[cfg(feature = "retro")]
        Self::Bars,
        #[cfg(feature = "retro")]
        Self::TerminalScene,
        #[cfg(feature = "retro")]
        Self::TestPattern,
        #[cfg(feature = "retro")]
        Self::TvSnow,
        #[cfg(feature = "pixel")]
        Self::Platformer,
        #[cfg(feature = "pixel")]
        Self::MetroidCave,
        #[cfg(feature = "pixel")]
        Self::CastleHall,
        #[cfg(feature = "pixel")]
        Self::PixelMountains,
        #[cfg(feature = "pixel")]
        Self::PixelItems,
        #[cfg(feature = "nature")]
        Self::Starfield,
        #[cfg(feature = "nature")]
        Self::Galaxy,
        #[cfg(feature = "nature")]
        Self::Fireworks,
        #[cfg(feature = "nature")]
        Self::Plasma,
        #[cfg(feature = "nature")]
        Self::Caustics,
        #[cfg(feature = "nature")]
        Self::Ocean,
        #[cfg(feature = "nature")]
        Self::Aurora,
        #[cfg(feature = "nature")]
        Self::Snow,
        #[cfg(feature = "nature")]
        Self::LavaLamp,
        #[cfg(feature = "nature")]
        Self::Embers,
        #[cfg(feature = "nature")]
        Self::Interference,
        #[cfg(feature = "nature")]
        Self::GradientFlow,
        #[cfg(feature = "nature")]
        Self::Spotlight,
        #[cfg(feature = "nature")]
        Self::Smoke,
        #[cfg(feature = "cyberpunk")]
        Self::Synthwave,
        #[cfg(feature = "cyberpunk")]
        Self::RainGlass,
        #[cfg(feature = "cyberpunk")]
        Self::NeonSigns,
        #[cfg(feature = "material3")]
        Self::M3Mesh,
        #[cfg(feature = "material3")]
        Self::M3Dots,
        #[cfg(feature = "material3")]
        Self::M3Loader,
        #[cfg(feature = "material3")]
        Self::M3Bars,
        #[cfg(feature = "matrix")]
        Self::MatrixDepth,
        #[cfg(feature = "retro")]
        Self::Oscilloscope,
        #[cfg(feature = "retro")]
        Self::Teletext,
        #[cfg(feature = "pixel")]
        Self::ForestParallax,
        #[cfg(feature = "pixel")]
        Self::PixelSea,
        #[cfg(feature = "pixel")]
        Self::MarioSky,
        #[cfg(feature = "pixel")]
        Self::Invaders,
        #[cfg(feature = "nature")]
        Self::Voronoi,
        #[cfg(feature = "nature")]
        Self::Clouds,
        #[cfg(feature = "nature")]
        Self::Tunnel,
        #[cfg(feature = "nature")]
        Self::Metaballs,
        #[cfg(feature = "nature")]
        Self::Julia,
        #[cfg(feature = "nature")]
        Self::Lightning,
        #[cfg(feature = "nature")]
        Self::RainDrops,
        #[cfg(feature = "nature")]
        Self::SineWaves,
        #[cfg(feature = "retro")]
        Self::PhosphorRadar,
        #[cfg(feature = "retro")]
        Self::VgaText,
        #[cfg(feature = "retro")]
        Self::C64Screen,
        #[cfg(feature = "retro")]
        Self::ZxLoading,
        #[cfg(feature = "retro")]
        Self::SmpteBars,
        #[cfg(feature = "ghostty")]
        Self::GtGears,
        #[cfg(feature = "ghostty")]
        Self::GtInsideMatrix,
        #[cfg(feature = "ghostty")]
        Self::GtNoiseFlow,
        #[cfg(feature = "nature")]
        Self::WinterSnowBack,
        #[cfg(feature = "matrix")]
        Self::MatrixFlight,
        #[cfg(feature = "cyberpunk")]
        Self::CyberpunkNightCity,
        #[cfg(feature = "cyberpunk")]
        Self::CyberpunkNightCityCyan,
        #[cfg(feature = "cyberpunk")]
        Self::CyberpunkNightCityRain,
        #[cfg(feature = "cyberpunk")]
        Self::SynthwaveScene,
        #[cfg(feature = "nature")]
        Self::ExpeditionPetalsBack,
        #[cfg(feature = "nature")]
        Self::ExpeditionPetalsBackLight,
        #[cfg(feature = "nature")]
        Self::LunarPetalsBack,
        #[cfg(feature = "nature")]
        Self::CelestialSky,
        #[cfg(feature = "nature")]
        Self::DuneDesert,
        #[cfg(feature = "ghibli")]
        Self::MoebiusDesert,
        #[cfg(feature = "ghibli")]
        Self::MoebiusDesertNight,
        #[cfg(feature = "ghibli")]
        Self::MoebiusDesertStorm,
        #[cfg(feature = "ghibli")]
        Self::GhibliValley,
        #[cfg(feature = "ghibli")]
        Self::GhibliValleyNight,
        #[cfg(feature = "ghibli")]
        Self::GhibliJungle,
        #[cfg(feature = "ghibli")]
        Self::GhibliValleyRain,
        #[cfg(feature = "cyberpunk")]
        Self::BladeCity,
        #[cfg(feature = "cyberpunk")]
        Self::BladeCityClear,
        #[cfg(feature = "cyberpunk")]
        Self::TurboCity,
        #[cfg(feature = "nature")]
        Self::MissionSLines,
        #[cfg(feature = "nature")]
        Self::MissionSLinesLight,
        #[cfg(feature = "nature")]
        Self::JediBattle,
        #[cfg(feature = "nature")]
        Self::JediBattleResistance,
        #[cfg(feature = "pixel")]
        Self::MarioPixelSky,
        #[cfg(feature = "pixel")]
        Self::MarioPixelSkyNight,
        #[cfg(feature = "pixel")]
        Self::MarioPixelSkyRain,
        #[cfg(feature = "pixel")]
        Self::McSky,
        #[cfg(feature = "pixel")]
        Self::McSkyNight,
        #[cfg(feature = "pixel")]
        Self::McSkyRain,
    ];

    /// The id the catalogue and chains name it by.
    #[must_use]
    pub const fn id(self) -> &'static str {
        GENERATOR_IDS[self as usize]
    }
}

const GENERATOR_IDS: &[&str] = &[
        #[cfg(feature = "cyberpunk")]
        "neon_grid",
        #[cfg(feature = "cyberpunk")]
        "glow_waves",
        #[cfg(feature = "cyberpunk")]
        "hex_pulse",
        #[cfg(feature = "cyberpunk")]
        "circuit",
        #[cfg(feature = "cyberpunk")]
        "hud_radar",
        #[cfg(feature = "cyberpunk")]
        "data_corrupt",
        #[cfg(feature = "cyberpunk")]
        "kv_glitch",
        #[cfg(feature = "cyberpunk")]
        "phantom_liberty",
        #[cfg(feature = "cyberpunk")]
        "neon_city",
        #[cfg(feature = "cyberpunk")]
        "br_city",
        #[cfg(feature = "cyberpunk")]
        "br_street",
        #[cfg(feature = "cyberpunk")]
        "br_tyrell",
        #[cfg(feature = "cyberpunk")]
        "br_off_world",
        #[cfg(feature = "cyberpunk")]
        "br_eye",
        #[cfg(feature = "ghibli")]
        "gh_sea",
        #[cfg(feature = "ghibli")]
        "gh_soot",
        #[cfg(feature = "ghibli")]
        "gh_night_train",
        #[cfg(feature = "ghibli")]
        "gh_laputa",
        #[cfg(feature = "ghibli")]
        "gh_pod",
        #[cfg(feature = "ghibli")]
        "gh_meadow",
        #[cfg(feature = "ghibli")]
        "gh_clouds",
        #[cfg(feature = "ghibli")]
        "gh_forest",
        #[cfg(feature = "ghibli")]
        "gh_sunset",
        #[cfg(feature = "ghibli")]
        "gh_rain_stop",
        #[cfg(feature = "ghibli")]
        "gh_lanterns",
        #[cfg(feature = "ghibli")]
        "gh_wheat",
        #[cfg(feature = "ghibli")]
        "gh_snow_cabin",
        #[cfg(feature = "ghibli")]
        "gh_sakura",
        #[cfg(feature = "nature")]
        "mandelbrot_zoom",
        #[cfg(feature = "dmt")]
        "dmt_breakthrough",
        #[cfg(feature = "dmt")]
        "dmt_machine_elves",
        #[cfg(feature = "dmt")]
        "dmt_flower_of_life",
        #[cfg(feature = "dmt")]
        "dmt_metatron",
        #[cfg(feature = "dmt")]
        "dmt_sri_yantra",
        #[cfg(feature = "dmt")]
        "dmt_merkaba",
        #[cfg(feature = "dmt")]
        "dmt_platonic",
        #[cfg(feature = "dmt")]
        "dmt_lotus_mandala",
        #[cfg(feature = "dmt")]
        "dmt_energy_body",
        #[cfg(feature = "dmt")]
        "dmt_third_eye",
        #[cfg(feature = "dmt")]
        "dmt_julia_mandala",
        #[cfg(feature = "dmt")]
        "dmt_apollonian",
        #[cfg(feature = "dmt")]
        "dmt_sierpinski",
        #[cfg(feature = "dmt")]
        "dmt_phyllotaxis",
        #[cfg(feature = "dmt")]
        "dmt_tree_of_life",
        #[cfg(feature = "dmt")]
        "dmt_chakra_wheels",
        #[cfg(feature = "dmt")]
        "dmt_sacred_mirror",
        #[cfg(feature = "dmt")]
        "dmt_indras_net",
        #[cfg(feature = "pixel")]
        "px_ocean",
        #[cfg(feature = "pixel")]
        "px_city",
        #[cfg(feature = "pixel")]
        "px_forest",
        #[cfg(feature = "pixel")]
        "px_space",
        #[cfg(feature = "pixel")]
        "px_dungeon",
        #[cfg(feature = "pixel")]
        "px_campfire",
        #[cfg(feature = "pixel")]
        "px_snow",
        #[cfg(feature = "pixel")]
        "px_reef",
        #[cfg(feature = "material3")]
        "m3_blobs",
        #[cfg(feature = "material3")]
        "m3_ripple",
        #[cfg(feature = "material3")]
        "m3_waves",
        #[cfg(feature = "material3")]
        "m3_elevation",
        #[cfg(feature = "material3")]
        "m3_morph",
        #[cfg(feature = "material3")]
        "m3_stripes",
        #[cfg(feature = "matrix")]
        "digital_rain",
        #[cfg(feature = "matrix")]
        "matrix_hallway",
        #[cfg(feature = "matrix")]
        "matrix_wall",
        #[cfg(feature = "retro")]
        "bars",
        #[cfg(feature = "retro")]
        "terminal_scene",
        #[cfg(feature = "retro")]
        "test_pattern",
        #[cfg(feature = "retro")]
        "tv_snow",
        #[cfg(feature = "pixel")]
        "platformer",
        #[cfg(feature = "pixel")]
        "metroid_cave",
        #[cfg(feature = "pixel")]
        "castle_hall",
        #[cfg(feature = "pixel")]
        "pixel_mountains",
        #[cfg(feature = "pixel")]
        "pixel_items",
        #[cfg(feature = "nature")]
        "starfield",
        #[cfg(feature = "nature")]
        "galaxy",
        #[cfg(feature = "nature")]
        "fireworks",
        #[cfg(feature = "nature")]
        "plasma",
        #[cfg(feature = "nature")]
        "caustics",
        #[cfg(feature = "nature")]
        "ocean",
        #[cfg(feature = "nature")]
        "aurora",
        #[cfg(feature = "nature")]
        "snow",
        #[cfg(feature = "nature")]
        "lava_lamp",
        #[cfg(feature = "nature")]
        "embers",
        #[cfg(feature = "nature")]
        "interference",
        #[cfg(feature = "nature")]
        "gradient_flow",
        #[cfg(feature = "nature")]
        "spotlight",
        #[cfg(feature = "nature")]
        "smoke",
        #[cfg(feature = "cyberpunk")]
        "synthwave",
        #[cfg(feature = "cyberpunk")]
        "rain_glass",
        #[cfg(feature = "cyberpunk")]
        "neon_signs",
        #[cfg(feature = "material3")]
        "m3_mesh",
        #[cfg(feature = "material3")]
        "m3_dots",
        #[cfg(feature = "material3")]
        "m3_loader",
        #[cfg(feature = "material3")]
        "m3_bars",
        #[cfg(feature = "matrix")]
        "matrix_depth",
        #[cfg(feature = "retro")]
        "oscilloscope",
        #[cfg(feature = "retro")]
        "teletext",
        #[cfg(feature = "pixel")]
        "forest_parallax",
        #[cfg(feature = "pixel")]
        "pixel_sea",
        #[cfg(feature = "pixel")]
        "mario_sky",
        #[cfg(feature = "pixel")]
        "invaders",
        #[cfg(feature = "nature")]
        "voronoi",
        #[cfg(feature = "nature")]
        "clouds",
        #[cfg(feature = "nature")]
        "tunnel",
        #[cfg(feature = "nature")]
        "metaballs",
        #[cfg(feature = "nature")]
        "julia",
        #[cfg(feature = "nature")]
        "lightning",
        #[cfg(feature = "nature")]
        "rain_drops",
        #[cfg(feature = "nature")]
        "sine_waves",
        #[cfg(feature = "retro")]
        "phosphor_radar",
        #[cfg(feature = "retro")]
        "vga_text",
        #[cfg(feature = "retro")]
        "c64_screen",
        #[cfg(feature = "retro")]
        "zx_loading",
        #[cfg(feature = "retro")]
        "smpte_bars",
        #[cfg(feature = "ghostty")]
        "gt_gears",
        #[cfg(feature = "ghostty")]
        "gt_inside_matrix",
        #[cfg(feature = "ghostty")]
        "gt_noise_flow",
        #[cfg(feature = "nature")]
        "winter_snow_back",
        #[cfg(feature = "matrix")]
        "matrix_flight",
        #[cfg(feature = "cyberpunk")]
        "cyberpunk_night_city",
        #[cfg(feature = "cyberpunk")]
        "cyberpunk_night_city_cyan",
        #[cfg(feature = "cyberpunk")]
        "cyberpunk_night_city_rain",
        #[cfg(feature = "cyberpunk")]
        "synthwave_scene",
        #[cfg(feature = "nature")]
        "expedition_petals_back",
        #[cfg(feature = "nature")]
        "expedition_petals_back_light",
        #[cfg(feature = "nature")]
        "lunar_petals_back",
        #[cfg(feature = "nature")]
        "celestial_sky",
        #[cfg(feature = "nature")]
        "dune_desert",
        #[cfg(feature = "ghibli")]
        "moebius_desert",
        #[cfg(feature = "ghibli")]
        "moebius_desert_night",
        #[cfg(feature = "ghibli")]
        "moebius_desert_storm",
        #[cfg(feature = "ghibli")]
        "ghibli_valley",
        #[cfg(feature = "ghibli")]
        "ghibli_valley_night",
        #[cfg(feature = "ghibli")]
        "ghibli_jungle",
        #[cfg(feature = "ghibli")]
        "ghibli_valley_rain",
        #[cfg(feature = "cyberpunk")]
        "blade_city",
        #[cfg(feature = "cyberpunk")]
        "blade_city_clear",
        #[cfg(feature = "cyberpunk")]
        "turbo_city",
        #[cfg(feature = "nature")]
        "mission_s_lines",
        #[cfg(feature = "nature")]
        "mission_s_lines_light",
        #[cfg(feature = "nature")]
        "jedi_battle",
        #[cfg(feature = "nature")]
        "jedi_battle_resistance",
        #[cfg(feature = "pixel")]
        "mario_pixel_sky",
        #[cfg(feature = "pixel")]
        "mario_pixel_sky_night",
        #[cfg(feature = "pixel")]
        "mario_pixel_sky_rain",
        #[cfg(feature = "pixel")]
        "mc_sky",
        #[cfg(feature = "pixel")]
        "mc_sky_night",
        #[cfg(feature = "pixel")]
        "mc_sky_rain",
];

/// A post effect, one variant per catalogued shader: pick one instead of naming it by a string.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Effect {
    #[doc = "Three layers of slanted rain that refract the picture"]
    #[cfg(feature = "cyberpunk")]
        BrRain,
    #[doc = "Teal shadows, orange highlights, halation around lights"]
    #[cfg(feature = "cyberpunk")]
        BrGrade,
    #[doc = "Horizontal blue streaks from bright lights"]
    #[cfg(feature = "cyberpunk")]
        BrAnamorphic,
    #[doc = "Rippled reflection of the picture in a rain-soaked street"]
    #[cfg(feature = "cyberpunk")]
        BrWet,
    #[doc = "Drifting haze that glows around the bright parts"]
    #[cfg(feature = "cyberpunk")]
        BrSmog,
    #[doc = "Sweeping beams from below the horizon"]
    #[cfg(feature = "cyberpunk")]
        BrSearchlights,
    #[doc = "Paper grain, soft colour and ink lines on the edges"]
    #[cfg(feature = "ghibli")]
        GhPainted,
    #[doc = "Warm bloom and lifted, blue-ish shadows"]
    #[cfg(feature = "ghibli")]
        GhDream,
    #[doc = "Wobbly edges, colour bleed, pooled pigment and paper fibres"]
    #[cfg(feature = "ghibli")]
        GhWatercolor,
    #[doc = "Sunbeams streaming in from the upper left"]
    #[cfg(feature = "ghibli")]
        GhGodrays,
    #[doc = "Blossom petals tumbling over the picture"]
    #[cfg(feature = "ghibli")]
        GhPetals,
    #[doc = "Slanted rain streaks with a cool, damp grade"]
    #[cfg(feature = "ghibli")]
        GhRain,
    #[doc = "Widescreen bars, warm highlights, teal shadows, halation and grain"]
    #[cfg(feature = "ghibli")]
        GhCinema,
    #[doc = "Mirrors the picture into a turning six-fold symmetry"]
    #[cfg(feature = "dmt")]
        DmtKaleidoscope,
    #[doc = "The image swells and ebbs with a prismatic colour split"]
    #[cfg(feature = "dmt")]
        DmtBreath,
    #[doc = "Spectral echoes trail every bright shape"]
    #[cfg(feature = "dmt")]
        DmtTracers,
    #[doc = "Outlines every edge in drifting rainbow light and a soft halo"]
    #[cfg(feature = "dmt")]
        DmtAura,
    #[doc = "Slow domain-warped flow, as if the picture were underwater"]
    #[cfg(feature = "dmt")]
        DmtLiquid,
    #[doc = "A glowing flower-of-life lattice laid over the picture"]
    #[cfg(feature = "dmt")]
        DmtSacredOverlay,
    #[doc = "Colours slide round the wheel, with boosted saturation"]
    #[cfg(feature = "dmt")]
        DmtHueFlow,
    #[doc = "Dark outline on the pixel grid where a bright shape meets a darker one"]
    #[cfg(feature = "pixel")]
        PxOutline,
    #[doc = "A few colour levels per channel with ordered dither"]
    #[cfg(feature = "pixel")]
        PxPosterize,
    #[doc = "Maps brightness onto the theme's colours as a dithered 4-step ramp"]
    #[cfg(feature = "pixel")]
        PxDuotone,
    #[doc = "Turns any frame into green phosphor with rain over it"]
    #[cfg(feature = "matrix")]
        MatrixVision,
    #[doc = "Curvature, scanlines, shadow mask, bloom, vignette, flicker"]
    #[cfg(feature = "retro")]
        Crt,
    #[doc = "Mono phosphor tube in the palette colour with glow and persistence streaks"]
    #[cfg(feature = "retro")]
        Phosphor,
    #[doc = "Tracking noise, line jitter, chroma bleed and tape grain"]
    #[cfg(feature = "retro")]
        Vhs,
    #[doc = "LCD RGB stripes and pixel gaps"]
    #[cfg(feature = "retro")]
        Tft,
    #[doc = "Mixes analogue snow over the frame"]
    #[cfg(feature = "retro")]
        StaticNoise,
    #[doc = "Blocky low-resolution look"]
    #[cfg(feature = "pixel")]
        Pixelate,
    #[doc = "Four green shades with ordered dither"]
    #[cfg(feature = "pixel")]
        Gameboy,
    #[doc = "Snaps to a fixed 16-colour console palette with dither"]
    #[cfg(feature = "pixel")]
        Pico16,
    #[doc = "Wide additive glow from bright areas"]
    #[cfg(feature = "cyberpunk")]
        Bloom,
    #[doc = "Block displacement, RGB split and flicker"]
    #[cfg(feature = "cyberpunk")]
        Glitch,
    #[doc = "Radial colour fringing"]
    #[cfg(feature = "cyberpunk")]
        Chromatic,
    #[doc = "Sobel outline glowing in the accent colour"]
    #[cfg(feature = "cyberpunk")]
        NeonEdges,
    #[doc = "Bands of light that rise through the picture, bending with noise and brightest in bright areas"]
    #[cfg(feature = "cyberpunk")]
        EnergyRise,
    #[doc = "Ordered dither between background and foreground"]
    #[cfg(feature = "retro")]
        Dither,
    #[doc = "Inverts colours"]
    #[cfg(feature = "retro")]
        Negative,
    #[doc = "Surface-tint wash and soft vignette like an M3 modal scrim"]
    #[cfg(feature = "material3")]
        M3Scrim,
    #[doc = "Rippling refraction"]
    #[cfg(feature = "nature")]
        WaterWarp,
    #[doc = "Rising shimmer"]
    #[cfg(feature = "nature")]
        HeatHaze,
    #[doc = "Six-fold mirror"]
    #[cfg(feature = "nature")]
        Kaleidoscope,
    #[doc = "Cyan projection: scan bands, jitter and fresnel edge"]
    #[cfg(feature = "cyberpunk")]
        Hologram,
    #[doc = "Glass-like blur with a tonal tint"]
    #[cfg(feature = "material3")]
        M3Blur,
    #[doc = "Monochrome phosphor from any source"]
    #[cfg(feature = "matrix")]
        MatrixTint,
    #[doc = "Dot, line, then the picture swells open, on a loop"]
    #[cfg(feature = "retro")]
        CrtBoot,
    #[doc = "Slipping vertical hold and a bright bar"]
    #[cfg(feature = "retro")]
        RollBar,
    #[doc = "Print dots sized by brightness"]
    #[cfg(feature = "retro")]
        Halftone,
    #[doc = "Brightness mapped to character-like cells"]
    #[cfg(feature = "retro")]
        AsciiArt,
    #[doc = "Cyan, magenta, white and black with dithering"]
    #[cfg(feature = "retro")]
        Cga,
    #[doc = "Darkened corners"]
    #[cfg(feature = "retro")]
        Vignette,
    #[doc = "Animated grain"]
    #[cfg(feature = "retro")]
        FilmGrain,
    #[doc = "Warm monochrome"]
    #[cfg(feature = "retro")]
        Sepia,
    #[doc = "Few tone levels per channel"]
    #[cfg(feature = "pixel")]
        Posterize,
    #[doc = "Curved amber-phosphor tube with scanlines and halo"]
    #[cfg(feature = "retro")]
        AmberMonitor,
    #[doc = "Long-persistence green glow and mild flicker"]
    #[cfg(feature = "retro")]
        GreenPhosphor,
    #[doc = "Black ink on a warm 1-bit paper screen"]
    #[cfg(feature = "retro")]
        PaperWhite,
    #[doc = "Aperture-grille stripes, damper wires and a bright tube"]
    #[cfg(feature = "retro")]
        Trinitron,
    #[doc = "Staggered RGB triads like a colour TV"]
    #[cfg(feature = "retro")]
        ShadowMask,
    #[doc = "Round dots on a dark grid"]
    #[cfg(feature = "retro")]
        DotMatrix,
    #[doc = "Only the outlines, drawn as bright phosphor lines"]
    #[cfg(feature = "retro")]
        VectorGlow,
    #[doc = "The 16 colours, dithered, inside a light-blue border"]
    #[cfg(feature = "retro")]
        C64,
    #[doc = "Six colours with artifact fringes"]
    #[cfg(feature = "retro")]
        AppleIi,
    #[doc = "Two colours per 8×8 attribute block"]
    #[cfg(feature = "retro")]
        ZxSpectrum,
    #[doc = "16-colour EGA palette with ordered dither"]
    #[cfg(feature = "retro")]
        Ega,
    #[doc = "Chroma smear and dot crawl"]
    #[cfg(feature = "retro")]
        CompositeNtsc,
    #[doc = "VCR tracking band with noise and shift"]
    #[cfg(feature = "retro")]
        AnalogTracking,
    #[doc = "A colourful wobble that settles every few seconds"]
    #[cfg(feature = "retro")]
        CrtDegauss,
    #[doc = "Warped glass, scanlines and a teal tint"]
    #[cfg(feature = "ghostty")]
        GtRetroTerminal,
    #[doc = "The same curved tube with the tint removed"]
    #[cfg(feature = "ghostty")]
        GtBetterCrt,
    #[doc = "Beam-shaped scanlines, RGB mask, curvature, bloom"]
    #[cfg(feature = "ghostty")]
        GtCrtLottes,
    #[doc = "Fringing, ghosting, grille, flicker, noise, vignette"]
    #[cfg(feature = "ghostty")]
        GtInGameCrt,
    #[doc = "Twitchy channel split and a perceptual (Oklab) glow"]
    #[cfg(feature = "ghostty")]
        GtGlowRgb,
    #[doc = "Fractal noise wobble with chromatic aberration"]
    #[cfg(feature = "ghostty")]
        GtDrunkard,
    #[doc = "A loop that calm-waits, then tears the picture"]
    #[cfg(feature = "ghostty")]
        GtGlitchy,
    #[doc = "Sun rays through the dark parts of the screen"]
    #[cfg(feature = "ghostty")]
        GtUnderwater,
    #[doc = "A field of tumbling cubes behind the text"]
    #[cfg(feature = "ghostty")]
        GtCubes,
    #[doc = "Glowing embers drifting up past the text"]
    #[cfg(feature = "ghostty")]
        GtSparks,
    #[doc = "Wisps rising from every glyph"]
    #[cfg(feature = "ghostty")]
        GtSmoke,
    #[doc = "Slow colour-cycling lava blobs in the background"]
    #[cfg(feature = "ghostty")]
        GtLava,
    #[doc = "A diagonal gradient where the screen is dark"]
    #[cfg(feature = "ghostty")]
        GtGradientBg,
    #[doc = "The same, slowly cycling through three colours"]
    #[cfg(feature = "ghostty")]
        GtAnimatedGradient,
    #[doc = "Big flakes drifting in front and a frosted rim"]
    #[cfg(feature = "nature")]
        WinterSnowFront,
    #[doc = "Scanlines, phosphor flicker, a rolling refresh bar, static and a curved vignette in phosphor green"]
    #[cfg(feature = "retro")]
        RetroCrtGreen,
    #[doc = "The same CRT in amber phosphor"]
    #[cfg(feature = "retro")]
        RetroCrtAmber,
    #[doc = "Jumping fine grain, lamp flicker, scratches, dust and a vignette: white light on the dark look"]
    #[cfg(feature = "retro")]
        NoirFilm,
    #[doc = "The same film on a light page: it turns to ink"]
    #[cfg(feature = "retro")]
        NoirFilmPaper,
    #[doc = "Rune rain in front of the interface, bright heads and fading tails"]
    #[cfg(feature = "matrix")]
        MatrixRainFront,
    #[doc = "The mid layer of falling runes, dimmer and slower than the front"]
    #[cfg(feature = "matrix")]
        MatrixRainMid,
    #[doc = "A wave of code that sweeps the screen now and then"]
    #[cfg(feature = "matrix")]
        MatrixSurge,
    #[doc = "Rows slide sideways and break into code, then settle"]
    #[cfg(feature = "matrix")]
        MatrixGlitch,
    #[doc = "Whatever is on screen is read out as a grid of code, cell by cell"]
    #[cfg(feature = "matrix")]
        MatrixScreenGlitch,
    #[doc = "Cyan and magenta scan lines, flicker and a glitch band over everything"]
    #[cfg(feature = "cyberpunk")]
        CyberpunkScan,
    #[doc = "Rows tear sideways and ghost in hot red and cool cyan, on a five second beat"]
    #[cfg(feature = "cyberpunk")]
        CyberpunkGlitchTitle,
    #[doc = "Blocks of the interface break up with hot and cool ghosts"]
    #[cfg(feature = "cyberpunk")]
        CyberpunkComponentGlitch,
    #[doc = "Tape noise, tracking lines and pink and cyan edges"]
    #[cfg(feature = "cyberpunk")]
        SynthwaveTape,
    #[doc = "A soft pink and cyan vignette, a warm light leak and a faint anamorphic streak"]
    #[cfg(feature = "cyberpunk")]
        SynthwaveFilter,
    #[doc = "Code rains down and turns the screen from pink to blue and back"]
    #[cfg(feature = "cyberpunk")]
        SynthwaveSurge,
    #[doc = "Letters flicker into code and settle, in blue metal"]
    #[cfg(feature = "cyberpunk")]
        SynthwaveHackerTitle,
    #[doc = "Slices of the screen turn to code, blue then pink"]
    #[cfg(feature = "cyberpunk")]
        SynthwaveScreenGlitch,
    #[doc = "A few big petals and a thin stream drifting in front, with a gust now and then"]
    #[cfg(feature = "nature")]
        ExpeditionPetalsFront,
    #[doc = "Whatever is on screen crumbles into petals and blows away, then returns"]
    #[cfg(feature = "nature")]
        ExpeditionGommage,
    #[doc = "Big petals and a ribbon of them in front, with a gust now and then"]
    #[cfg(feature = "nature")]
        LunarPetalsFront,
    #[doc = "The screen turns to petals and gold, and blows away"]
    #[cfg(feature = "nature")]
        LunarGommage,
    #[doc = "Clouds drifting over the picture, lit by the hour"]
    #[cfg(feature = "nature")]
        CelestialClouds,
    #[doc = "Gusts of sand streaming across the picture"]
    #[cfg(feature = "nature")]
        DuneSand,
    #[doc = "The picture shears and fills with sand in a storm that comes and goes"]
    #[cfg(feature = "nature")]
        DuneStorm,
    #[doc = "The grain of the paper and a few seeds drifting up, all in ink"]
    #[cfg(feature = "ghibli")]
        MoebiusPaper,
    #[doc = "Pen-drawn rain streaks over the picture"]
    #[cfg(feature = "ghibli")]
        MoebiusRain,
    #[doc = "Pen-drawn snow drifting over the picture"]
    #[cfg(feature = "ghibli")]
        MoebiusSnow,
    #[doc = "The grain of the paper and seeds on the wind, or glowing spores in the jungle"]
    #[cfg(feature = "ghibli")]
        GhibliPaper,
    #[doc = "Glowing spores of the Toxic Jungle"]
    #[cfg(feature = "ghibli")]
        GhibliSpores,
    #[doc = "A holographic HUD grid, a rolling line, phosphor tint, mains flicker and glitch slices"]
    #[cfg(feature = "cyberpunk")]
        BladeHud,
    #[doc = "The letters shear and jitter in strips, then settle in warm light"]
    #[cfg(feature = "cyberpunk")]
        BladeTitle,
    #[doc = "Strips of the screen shear sideways with hot and cool ghosts"]
    #[cfg(feature = "cyberpunk")]
        BladeScreen,
    #[doc = "Cards break into plates that turn and slide about, seams lit and electricity arcing, every eight seconds"]
    #[cfg(feature = "cyberpunk")]
        TurboScreen,
    #[doc = "Cards are burned away by a running light, tile by tile, and drawn again in lines"]
    #[cfg(feature = "nature")]
        MissionScreen,
    #[doc = "Each letter is drawn by its own laser line, catches a gloss, stays a while and burns away"]
    #[cfg(feature = "nature")]
        MissionTitle,
    #[doc = "A thin holo scan band and a few ships flying in front of the interface, in red kyber"]
    #[cfg(feature = "nature")]
        JediFrontRed,
    #[doc = "The same, in green kyber with the Resistance ships"]
    #[cfg(feature = "nature")]
        JediFrontGreen,
    #[doc = "Letters flicker in as a hologram, then turn to gold"]
    #[cfg(feature = "nature")]
        JediTitle,
    #[doc = "The picture is projected as a scan-lined blue hologram"]
    #[cfg(feature = "nature")]
        JediHologram,
    #[doc = "Blocky clouds and the weather drifting in front of a scene"]
    #[cfg(feature = "pixel")]
        MarioPixelClouds,
    #[doc = "Mario runs along the ground in front of the picture, in pixels"]
    #[cfg(feature = "pixel")]
        MarioRunner,
    #[doc = "Square clouds and the weather over a picture"]
    #[cfg(feature = "pixel")]
        McClouds,
    #[doc = "Grass and dirt blocks along the bottom of the picture"]
    #[cfg(feature = "pixel")]
        McGround,
}

impl Effect {
    /// Every one, in catalogue order.
    pub const ALL: &[Self] = &[
        #[cfg(feature = "cyberpunk")]
        Self::BrRain,
        #[cfg(feature = "cyberpunk")]
        Self::BrGrade,
        #[cfg(feature = "cyberpunk")]
        Self::BrAnamorphic,
        #[cfg(feature = "cyberpunk")]
        Self::BrWet,
        #[cfg(feature = "cyberpunk")]
        Self::BrSmog,
        #[cfg(feature = "cyberpunk")]
        Self::BrSearchlights,
        #[cfg(feature = "ghibli")]
        Self::GhPainted,
        #[cfg(feature = "ghibli")]
        Self::GhDream,
        #[cfg(feature = "ghibli")]
        Self::GhWatercolor,
        #[cfg(feature = "ghibli")]
        Self::GhGodrays,
        #[cfg(feature = "ghibli")]
        Self::GhPetals,
        #[cfg(feature = "ghibli")]
        Self::GhRain,
        #[cfg(feature = "ghibli")]
        Self::GhCinema,
        #[cfg(feature = "dmt")]
        Self::DmtKaleidoscope,
        #[cfg(feature = "dmt")]
        Self::DmtBreath,
        #[cfg(feature = "dmt")]
        Self::DmtTracers,
        #[cfg(feature = "dmt")]
        Self::DmtAura,
        #[cfg(feature = "dmt")]
        Self::DmtLiquid,
        #[cfg(feature = "dmt")]
        Self::DmtSacredOverlay,
        #[cfg(feature = "dmt")]
        Self::DmtHueFlow,
        #[cfg(feature = "pixel")]
        Self::PxOutline,
        #[cfg(feature = "pixel")]
        Self::PxPosterize,
        #[cfg(feature = "pixel")]
        Self::PxDuotone,
        #[cfg(feature = "matrix")]
        Self::MatrixVision,
        #[cfg(feature = "retro")]
        Self::Crt,
        #[cfg(feature = "retro")]
        Self::Phosphor,
        #[cfg(feature = "retro")]
        Self::Vhs,
        #[cfg(feature = "retro")]
        Self::Tft,
        #[cfg(feature = "retro")]
        Self::StaticNoise,
        #[cfg(feature = "pixel")]
        Self::Pixelate,
        #[cfg(feature = "pixel")]
        Self::Gameboy,
        #[cfg(feature = "pixel")]
        Self::Pico16,
        #[cfg(feature = "cyberpunk")]
        Self::Bloom,
        #[cfg(feature = "cyberpunk")]
        Self::Glitch,
        #[cfg(feature = "cyberpunk")]
        Self::Chromatic,
        #[cfg(feature = "cyberpunk")]
        Self::NeonEdges,
        #[cfg(feature = "cyberpunk")]
        Self::EnergyRise,
        #[cfg(feature = "retro")]
        Self::Dither,
        #[cfg(feature = "retro")]
        Self::Negative,
        #[cfg(feature = "material3")]
        Self::M3Scrim,
        #[cfg(feature = "nature")]
        Self::WaterWarp,
        #[cfg(feature = "nature")]
        Self::HeatHaze,
        #[cfg(feature = "nature")]
        Self::Kaleidoscope,
        #[cfg(feature = "cyberpunk")]
        Self::Hologram,
        #[cfg(feature = "material3")]
        Self::M3Blur,
        #[cfg(feature = "matrix")]
        Self::MatrixTint,
        #[cfg(feature = "retro")]
        Self::CrtBoot,
        #[cfg(feature = "retro")]
        Self::RollBar,
        #[cfg(feature = "retro")]
        Self::Halftone,
        #[cfg(feature = "retro")]
        Self::AsciiArt,
        #[cfg(feature = "retro")]
        Self::Cga,
        #[cfg(feature = "retro")]
        Self::Vignette,
        #[cfg(feature = "retro")]
        Self::FilmGrain,
        #[cfg(feature = "retro")]
        Self::Sepia,
        #[cfg(feature = "pixel")]
        Self::Posterize,
        #[cfg(feature = "retro")]
        Self::AmberMonitor,
        #[cfg(feature = "retro")]
        Self::GreenPhosphor,
        #[cfg(feature = "retro")]
        Self::PaperWhite,
        #[cfg(feature = "retro")]
        Self::Trinitron,
        #[cfg(feature = "retro")]
        Self::ShadowMask,
        #[cfg(feature = "retro")]
        Self::DotMatrix,
        #[cfg(feature = "retro")]
        Self::VectorGlow,
        #[cfg(feature = "retro")]
        Self::C64,
        #[cfg(feature = "retro")]
        Self::AppleIi,
        #[cfg(feature = "retro")]
        Self::ZxSpectrum,
        #[cfg(feature = "retro")]
        Self::Ega,
        #[cfg(feature = "retro")]
        Self::CompositeNtsc,
        #[cfg(feature = "retro")]
        Self::AnalogTracking,
        #[cfg(feature = "retro")]
        Self::CrtDegauss,
        #[cfg(feature = "ghostty")]
        Self::GtRetroTerminal,
        #[cfg(feature = "ghostty")]
        Self::GtBetterCrt,
        #[cfg(feature = "ghostty")]
        Self::GtCrtLottes,
        #[cfg(feature = "ghostty")]
        Self::GtInGameCrt,
        #[cfg(feature = "ghostty")]
        Self::GtGlowRgb,
        #[cfg(feature = "ghostty")]
        Self::GtDrunkard,
        #[cfg(feature = "ghostty")]
        Self::GtGlitchy,
        #[cfg(feature = "ghostty")]
        Self::GtUnderwater,
        #[cfg(feature = "ghostty")]
        Self::GtCubes,
        #[cfg(feature = "ghostty")]
        Self::GtSparks,
        #[cfg(feature = "ghostty")]
        Self::GtSmoke,
        #[cfg(feature = "ghostty")]
        Self::GtLava,
        #[cfg(feature = "ghostty")]
        Self::GtGradientBg,
        #[cfg(feature = "ghostty")]
        Self::GtAnimatedGradient,
        #[cfg(feature = "nature")]
        Self::WinterSnowFront,
        #[cfg(feature = "retro")]
        Self::RetroCrtGreen,
        #[cfg(feature = "retro")]
        Self::RetroCrtAmber,
        #[cfg(feature = "retro")]
        Self::NoirFilm,
        #[cfg(feature = "retro")]
        Self::NoirFilmPaper,
        #[cfg(feature = "matrix")]
        Self::MatrixRainFront,
        #[cfg(feature = "matrix")]
        Self::MatrixRainMid,
        #[cfg(feature = "matrix")]
        Self::MatrixSurge,
        #[cfg(feature = "matrix")]
        Self::MatrixGlitch,
        #[cfg(feature = "matrix")]
        Self::MatrixScreenGlitch,
        #[cfg(feature = "cyberpunk")]
        Self::CyberpunkScan,
        #[cfg(feature = "cyberpunk")]
        Self::CyberpunkGlitchTitle,
        #[cfg(feature = "cyberpunk")]
        Self::CyberpunkComponentGlitch,
        #[cfg(feature = "cyberpunk")]
        Self::SynthwaveTape,
        #[cfg(feature = "cyberpunk")]
        Self::SynthwaveFilter,
        #[cfg(feature = "cyberpunk")]
        Self::SynthwaveSurge,
        #[cfg(feature = "cyberpunk")]
        Self::SynthwaveHackerTitle,
        #[cfg(feature = "cyberpunk")]
        Self::SynthwaveScreenGlitch,
        #[cfg(feature = "nature")]
        Self::ExpeditionPetalsFront,
        #[cfg(feature = "nature")]
        Self::ExpeditionGommage,
        #[cfg(feature = "nature")]
        Self::LunarPetalsFront,
        #[cfg(feature = "nature")]
        Self::LunarGommage,
        #[cfg(feature = "nature")]
        Self::CelestialClouds,
        #[cfg(feature = "nature")]
        Self::DuneSand,
        #[cfg(feature = "nature")]
        Self::DuneStorm,
        #[cfg(feature = "ghibli")]
        Self::MoebiusPaper,
        #[cfg(feature = "ghibli")]
        Self::MoebiusRain,
        #[cfg(feature = "ghibli")]
        Self::MoebiusSnow,
        #[cfg(feature = "ghibli")]
        Self::GhibliPaper,
        #[cfg(feature = "ghibli")]
        Self::GhibliSpores,
        #[cfg(feature = "cyberpunk")]
        Self::BladeHud,
        #[cfg(feature = "cyberpunk")]
        Self::BladeTitle,
        #[cfg(feature = "cyberpunk")]
        Self::BladeScreen,
        #[cfg(feature = "cyberpunk")]
        Self::TurboScreen,
        #[cfg(feature = "nature")]
        Self::MissionScreen,
        #[cfg(feature = "nature")]
        Self::MissionTitle,
        #[cfg(feature = "nature")]
        Self::JediFrontRed,
        #[cfg(feature = "nature")]
        Self::JediFrontGreen,
        #[cfg(feature = "nature")]
        Self::JediTitle,
        #[cfg(feature = "nature")]
        Self::JediHologram,
        #[cfg(feature = "pixel")]
        Self::MarioPixelClouds,
        #[cfg(feature = "pixel")]
        Self::MarioRunner,
        #[cfg(feature = "pixel")]
        Self::McClouds,
        #[cfg(feature = "pixel")]
        Self::McGround,
    ];

    /// The id the catalogue and chains name it by.
    #[must_use]
    pub const fn id(self) -> &'static str {
        EFFECT_IDS[self as usize]
    }
}

const EFFECT_IDS: &[&str] = &[
        #[cfg(feature = "cyberpunk")]
        "br_rain",
        #[cfg(feature = "cyberpunk")]
        "br_grade",
        #[cfg(feature = "cyberpunk")]
        "br_anamorphic",
        #[cfg(feature = "cyberpunk")]
        "br_wet",
        #[cfg(feature = "cyberpunk")]
        "br_smog",
        #[cfg(feature = "cyberpunk")]
        "br_searchlights",
        #[cfg(feature = "ghibli")]
        "gh_painted",
        #[cfg(feature = "ghibli")]
        "gh_dream",
        #[cfg(feature = "ghibli")]
        "gh_watercolor",
        #[cfg(feature = "ghibli")]
        "gh_godrays",
        #[cfg(feature = "ghibli")]
        "gh_petals",
        #[cfg(feature = "ghibli")]
        "gh_rain",
        #[cfg(feature = "ghibli")]
        "gh_cinema",
        #[cfg(feature = "dmt")]
        "dmt_kaleidoscope",
        #[cfg(feature = "dmt")]
        "dmt_breath",
        #[cfg(feature = "dmt")]
        "dmt_tracers",
        #[cfg(feature = "dmt")]
        "dmt_aura",
        #[cfg(feature = "dmt")]
        "dmt_liquid",
        #[cfg(feature = "dmt")]
        "dmt_sacred_overlay",
        #[cfg(feature = "dmt")]
        "dmt_hue_flow",
        #[cfg(feature = "pixel")]
        "px_outline",
        #[cfg(feature = "pixel")]
        "px_posterize",
        #[cfg(feature = "pixel")]
        "px_duotone",
        #[cfg(feature = "matrix")]
        "matrix_vision",
        #[cfg(feature = "retro")]
        "crt",
        #[cfg(feature = "retro")]
        "phosphor",
        #[cfg(feature = "retro")]
        "vhs",
        #[cfg(feature = "retro")]
        "tft",
        #[cfg(feature = "retro")]
        "static_noise",
        #[cfg(feature = "pixel")]
        "pixelate",
        #[cfg(feature = "pixel")]
        "gameboy",
        #[cfg(feature = "pixel")]
        "pico16",
        #[cfg(feature = "cyberpunk")]
        "bloom",
        #[cfg(feature = "cyberpunk")]
        "glitch",
        #[cfg(feature = "cyberpunk")]
        "chromatic",
        #[cfg(feature = "cyberpunk")]
        "neon_edges",
        #[cfg(feature = "cyberpunk")]
        "energy_rise",
        #[cfg(feature = "retro")]
        "dither",
        #[cfg(feature = "retro")]
        "negative",
        #[cfg(feature = "material3")]
        "m3_scrim",
        #[cfg(feature = "nature")]
        "water_warp",
        #[cfg(feature = "nature")]
        "heat_haze",
        #[cfg(feature = "nature")]
        "kaleidoscope",
        #[cfg(feature = "cyberpunk")]
        "hologram",
        #[cfg(feature = "material3")]
        "m3_blur",
        #[cfg(feature = "matrix")]
        "matrix_tint",
        #[cfg(feature = "retro")]
        "crt_boot",
        #[cfg(feature = "retro")]
        "roll_bar",
        #[cfg(feature = "retro")]
        "halftone",
        #[cfg(feature = "retro")]
        "ascii_art",
        #[cfg(feature = "retro")]
        "cga",
        #[cfg(feature = "retro")]
        "vignette",
        #[cfg(feature = "retro")]
        "film_grain",
        #[cfg(feature = "retro")]
        "sepia",
        #[cfg(feature = "pixel")]
        "posterize",
        #[cfg(feature = "retro")]
        "amber_monitor",
        #[cfg(feature = "retro")]
        "green_phosphor",
        #[cfg(feature = "retro")]
        "paper_white",
        #[cfg(feature = "retro")]
        "trinitron",
        #[cfg(feature = "retro")]
        "shadow_mask",
        #[cfg(feature = "retro")]
        "dot_matrix",
        #[cfg(feature = "retro")]
        "vector_glow",
        #[cfg(feature = "retro")]
        "c64",
        #[cfg(feature = "retro")]
        "apple_ii",
        #[cfg(feature = "retro")]
        "zx_spectrum",
        #[cfg(feature = "retro")]
        "ega",
        #[cfg(feature = "retro")]
        "composite_ntsc",
        #[cfg(feature = "retro")]
        "analog_tracking",
        #[cfg(feature = "retro")]
        "crt_degauss",
        #[cfg(feature = "ghostty")]
        "gt_retro_terminal",
        #[cfg(feature = "ghostty")]
        "gt_better_crt",
        #[cfg(feature = "ghostty")]
        "gt_crt_lottes",
        #[cfg(feature = "ghostty")]
        "gt_in_game_crt",
        #[cfg(feature = "ghostty")]
        "gt_glow_rgb",
        #[cfg(feature = "ghostty")]
        "gt_drunkard",
        #[cfg(feature = "ghostty")]
        "gt_glitchy",
        #[cfg(feature = "ghostty")]
        "gt_underwater",
        #[cfg(feature = "ghostty")]
        "gt_cubes",
        #[cfg(feature = "ghostty")]
        "gt_sparks",
        #[cfg(feature = "ghostty")]
        "gt_smoke",
        #[cfg(feature = "ghostty")]
        "gt_lava",
        #[cfg(feature = "ghostty")]
        "gt_gradient_bg",
        #[cfg(feature = "ghostty")]
        "gt_animated_gradient",
        #[cfg(feature = "nature")]
        "winter_snow_front",
        #[cfg(feature = "retro")]
        "retro_crt_green",
        #[cfg(feature = "retro")]
        "retro_crt_amber",
        #[cfg(feature = "retro")]
        "noir_film",
        #[cfg(feature = "retro")]
        "noir_film_paper",
        #[cfg(feature = "matrix")]
        "matrix_rain_front",
        #[cfg(feature = "matrix")]
        "matrix_rain_mid",
        #[cfg(feature = "matrix")]
        "matrix_surge",
        #[cfg(feature = "matrix")]
        "matrix_glitch",
        #[cfg(feature = "matrix")]
        "matrix_screen_glitch",
        #[cfg(feature = "cyberpunk")]
        "cyberpunk_scan",
        #[cfg(feature = "cyberpunk")]
        "cyberpunk_glitch_title",
        #[cfg(feature = "cyberpunk")]
        "cyberpunk_component_glitch",
        #[cfg(feature = "cyberpunk")]
        "synthwave_tape",
        #[cfg(feature = "cyberpunk")]
        "synthwave_filter",
        #[cfg(feature = "cyberpunk")]
        "synthwave_surge",
        #[cfg(feature = "cyberpunk")]
        "synthwave_hacker_title",
        #[cfg(feature = "cyberpunk")]
        "synthwave_screen_glitch",
        #[cfg(feature = "nature")]
        "expedition_petals_front",
        #[cfg(feature = "nature")]
        "expedition_gommage",
        #[cfg(feature = "nature")]
        "lunar_petals_front",
        #[cfg(feature = "nature")]
        "lunar_gommage",
        #[cfg(feature = "nature")]
        "celestial_clouds",
        #[cfg(feature = "nature")]
        "dune_sand",
        #[cfg(feature = "nature")]
        "dune_storm",
        #[cfg(feature = "ghibli")]
        "moebius_paper",
        #[cfg(feature = "ghibli")]
        "moebius_rain",
        #[cfg(feature = "ghibli")]
        "moebius_snow",
        #[cfg(feature = "ghibli")]
        "ghibli_paper",
        #[cfg(feature = "ghibli")]
        "ghibli_spores",
        #[cfg(feature = "cyberpunk")]
        "blade_hud",
        #[cfg(feature = "cyberpunk")]
        "blade_title",
        #[cfg(feature = "cyberpunk")]
        "blade_screen",
        #[cfg(feature = "cyberpunk")]
        "turbo_screen",
        #[cfg(feature = "nature")]
        "mission_screen",
        #[cfg(feature = "nature")]
        "mission_title",
        #[cfg(feature = "nature")]
        "jedi_front_red",
        #[cfg(feature = "nature")]
        "jedi_front_green",
        #[cfg(feature = "nature")]
        "jedi_title",
        #[cfg(feature = "nature")]
        "jedi_hologram",
        #[cfg(feature = "pixel")]
        "mario_pixel_clouds",
        #[cfg(feature = "pixel")]
        "mario_runner",
        #[cfg(feature = "pixel")]
        "mc_clouds",
        #[cfg(feature = "pixel")]
        "mc_ground",
];
