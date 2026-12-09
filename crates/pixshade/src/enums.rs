//! The catalogue as types: [`Generator`] and [`Effect`] are enums with one variant per shader, so a chain is built without
//! naming a shader by a string and a wrong name is a compile error.
//!
//! ```
//! use pixshade::{Effect, Generator};
//!
//! let chain = Generator::NeonGrid.then(Effect::Crt).then(Effect::Vignette);
//! assert_eq!(chain.text(), "neon_grid|crt|vignette");
//! ```
//!
//! The variants are generated from the catalogue (`just enums`); a test fails while they are out of date.

#[cfg(feature = "std")]
use crate::Chain;
use crate::{Family, Info, by_id};

mod ids {
    //! Generated: the enums.
    include!("enum_ids.rs");
}
pub use ids::{Effect, Generator};

macro_rules! typed {
    ($ty:ident, $what:literal) => {
        impl $ty {
            /// The catalogue entry.
            #[must_use]
            pub fn info(self) -> &'static Info {
                #[cfg(feature = "std")]
                {
                    static TABLE: std::sync::OnceLock<Vec<&'static Info>> =
                        std::sync::OnceLock::new();
                    TABLE.get_or_init(|| {
                        Self::ALL
                            .iter()
                            .map(|s| {
                                by_id(s.id()).expect(concat!(
                                    "a ",
                                    $what,
                                    " that is in the catalogue"
                                ))
                            })
                            .collect()
                    })[self as usize]
                }
                #[cfg(not(feature = "std"))]
                {
                    by_id(self.id()).expect(concat!("a ", $what, " that is in the catalogue"))
                }
            }

            /// A name to show.
            #[must_use]
            pub fn name(self) -> &'static str {
                self.info().name
            }

            /// One line about it.
            #[must_use]
            pub fn desc(self) -> &'static str {
                self.info().desc
            }

            /// The look it belongs to.
            #[must_use]
            pub fn family(self) -> Family {
                self.info().family
            }

            /// The one with this id, if there is one.
            #[must_use]
            pub fn from_id(id: &str) -> Option<Self> {
                Self::ALL.iter().copied().find(|s| s.id() == id)
            }

            /// Those of one family.
            pub fn of(family: Family) -> impl Iterator<Item = Self> {
                Self::ALL
                    .iter()
                    .copied()
                    .filter(move |s| s.family() == family)
            }
        }

        impl From<$ty> for &'static Info {
            fn from(s: $ty) -> Self {
                s.info()
            }
        }
    };
}

typed!(Generator, "generator");
typed!(Effect, "post effect");

#[cfg(feature = "std")]
impl Generator {
    /// A chain of this generator and `effect`; add more with [`Chain::then`].
    #[must_use]
    pub fn then(self, effect: Effect) -> Chain {
        Chain::from(self).then(effect)
    }
}

#[cfg(feature = "std")]
impl From<Generator> for Chain {
    fn from(g: Generator) -> Self {
        Self::of(&[g.info()]).expect("a generator alone is a chain")
    }
}

#[cfg(feature = "std")]
impl Chain {
    /// This chain and one more post effect, at the end.
    #[must_use]
    pub fn then(mut self, effect: Effect) -> Self {
        self.0.push(effect.info());
        self
    }

    /// This chain and several more post effects, at the end.
    #[must_use]
    pub fn then_all(self, effects: impl IntoIterator<Item = Effect>) -> Self {
        effects.into_iter().fold(self, Self::then)
    }
}

#[cfg(all(test, feature = "std"))]
mod tests {
    use super::*;
    use crate::{Chain, Kind, catalog};

    #[test]
    fn the_enums_are_the_catalogue_both_ways() {
        let gens = catalog()
            .iter()
            .filter(|s| s.kind == Kind::Generator)
            .map(|s| s.id);
        let effects = catalog()
            .iter()
            .filter(|s| s.kind == Kind::Post)
            .map(|s| s.id);
        assert!(
            gens.eq(Generator::ALL.iter().map(|g| g.id())),
            "crates/pixshade/src/enum_ids.rs is stale: run `just enums`"
        );
        assert!(
            effects.eq(Effect::ALL.iter().map(|e| e.id())),
            "crates/pixshade/src/enum_ids.rs is stale: run `just enums`"
        );
    }

    #[test]
    fn a_variant_knows_its_catalogue_entry() {
        assert_eq!(Generator::NeonGrid.id(), "neon_grid");
        assert_eq!(Generator::NeonGrid.info().kind, Kind::Generator);
        assert_eq!(Effect::Crt.info().kind, Kind::Post);
        assert_eq!(Generator::from_id("neon_grid"), Some(Generator::NeonGrid));
        assert_eq!(Generator::from_id("crt"), None);
        assert!(Generator::of(Family::Nature).count() > 10);
    }

    #[test]
    fn chains_are_built_without_strings_and_always_in_order() {
        let c = Generator::NeonGrid
            .then(Effect::Crt)
            .then_all([Effect::Vignette, Effect::Bloom]);
        assert_eq!(c.text(), "neon_grid|crt|vignette|bloom");
        assert_eq!(Chain::from(Generator::Plasma).text(), "plasma");
    }
}
