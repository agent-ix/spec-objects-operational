//! Compile-time access to operational module files consumed by Dossier.
//!
//! Operational module paths are relative to the module root. The included
//! recovery fixtures retain their `tests/` paths for Dossier's test staging.
//! The bytes are embedded directly from the source tree.

#![forbid(unsafe_code)]

/// One file from the operational module checkout.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Asset {
    /// Module-relative path, or a `tests/` path for a Dossier fixture.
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
