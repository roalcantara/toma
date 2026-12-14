//! Build-time version string for `toma`.

/// Release builds set `TOMA_VERSION`; every other build reports the manifest's version.
pub const VERSION: &str = match option_env!("TOMA_VERSION") {
    Some(version) => version,
    None => env!("CARGO_PKG_VERSION"),
};
