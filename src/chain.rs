//! Chains: a generator and then post effects.

use crate::{Info, Kind, by_id};

/// Why a chain was refused.
#[derive(Debug, PartialEq, Eq)]
pub enum ChainError {
    /// Nothing was named.
    Empty,
    /// An id that is not in the catalogue.
    Unknown(String),
    /// A generator after the first place, or a post effect in it.
    Order(String),
}

impl core::fmt::Display for ChainError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Empty => write!(f, "empty chain"),
            Self::Unknown(s) => write!(f, "unknown shader `{s}`"),
            Self::Order(s) => write!(
                f,
                "`{s}` is in the wrong place: a chain is one generator, then post effects"
            ),
        }
    }
}
impl std::error::Error for ChainError {}

/// A generator and then post effects.
#[derive(Clone, Debug)]
pub struct Chain(pub(crate) Vec<&'static Info>);

impl Chain {
    /// A chain of ids: a generator first.
    ///
    /// # Errors
    /// An empty list, an unknown id, or a generator and post effects out of order.
    pub fn new(ids: &[&str]) -> Result<Self, ChainError> {
        if ids.is_empty() {
            return Err(ChainError::Empty);
        }
        let mut out = Vec::with_capacity(ids.len());
        for (i, id) in ids.iter().enumerate() {
            let info = by_id(id).ok_or_else(|| ChainError::Unknown((*id).to_string()))?;
            if (i == 0) != (info.kind == Kind::Generator) {
                return Err(ChainError::Order((*id).to_string()));
            }
            out.push(info);
        }
        Ok(Self(out))
    }

    /// A chain of catalogued shaders: a generator first.
    ///
    /// # Errors
    /// An empty list, or a generator and post effects out of order.
    pub fn of(shaders: &[&'static Info]) -> Result<Self, ChainError> {
        if shaders.is_empty() {
            return Err(ChainError::Empty);
        }
        for (i, info) in shaders.iter().enumerate() {
            if (i == 0) != info.is_generator() {
                return Err(ChainError::Order(info.id.to_string()));
            }
        }
        Ok(Self(shaders.to_vec()))
    }

    /// A chain from text: ids separated by `|`, as in `"neon_grid|crt"`.
    ///
    /// # Errors
    /// As [`Chain::new`].
    pub fn parse(text: &str) -> Result<Self, ChainError> {
        let ids: Vec<&str> = text
            .split('|')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect();
        Self::new(&ids)
    }

    /// The shaders, in order.
    pub fn shaders(&self) -> &[&'static Info] {
        &self.0
    }

    /// The ids, joined as [`Chain::parse`] reads them.
    pub fn text(&self) -> String {
        self.0.iter().map(|s| s.id).collect::<Vec<_>>().join("|")
    }
}
