//! Compile-time access to operational module files consumed by Dossier.
//!
//! Paths are relative to the operational repository checkout, preserving the
//! layout used by its module and recovery fixtures. The bytes are embedded
//! directly from the source tree.

#![forbid(unsafe_code)]

/// One file from the operational module checkout.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Asset {
    /// Path relative to the checkout root, using `/` separators.
    pub path: &'static str,
    /// Exact source bytes of the asset.
    pub bytes: &'static [u8],
}

include!(concat!(env!("OUT_DIR"), "/assets.rs"));

/// Return all embedded files in stable path order.
#[must_use]
pub fn assets() -> &'static [Asset] {
    ASSETS
}
