//! A parameter set that's parsed and written again without a change has to come back bit for bit.

pub mod bitio;
pub mod config;
pub mod error;
pub mod extract;
pub mod hevc;
pub mod naming;
pub mod pipeline;
pub mod probe;
pub mod remux;
pub mod timing;
pub mod tools;
pub mod uimodel;

pub use error::{Error, Result};

/// CI sets `NVHVC_VERSION` when it builds.
pub const VERSION: &str = match option_env!("NVHVC_VERSION") {
    Some(version) if !version.is_empty() => version,
    _ => env!("CARGO_PKG_VERSION"),
};

// `.cargo/config.toml` builds for x86-64-v3, and a `RUSTFLAGS` variable replaces that setting.
// A build CI stamps with a version is one it ships, so it stops here without AVX2.
#[cfg(all(target_arch = "x86_64", not(target_feature = "avx2")))]
const _: () = assert!(
    option_env!("NVHVC_VERSION").is_none(),
    "a build with NVHVC_VERSION set must target x86-64-v3; see .cargo/config.toml"
);
