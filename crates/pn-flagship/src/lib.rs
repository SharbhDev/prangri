//! Pure-Rust zero-dependency Tier-2 WebGL2 PBR engine for Prangri (`pn-flagship`).

pub mod core;
pub mod world;

pub use crate::core::webgl2::boot::emit_boot_js;
pub use crate::core::webgl2::encoder::FlagshipEngine;
pub use crate::core::webgl2::shaders::total_glsl_bytes;
pub use crate::world::PrangriWorld;

#[cfg(test)]
mod tests_waves_early;
#[cfg(test)]
mod tests_waves_latest;
#[cfg(test)]
mod tests_waves_recent;
