//! Hook for the GPU build: `pixshade-kernels` swaps in the float traits
//! `no_std` needs. Empty on the host, and on `no_std` the maths crate's.

#[cfg(feature = "libm")]
pub use crate::math::prelude::*;
