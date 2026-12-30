//! C11 ABI mirrors and optional safe wrappers over Wave 3 Shulni packages
//! (`wave3/pn_seam`, `wave3/pn_core`, `wave3/pn_widgets`, `wave3/pn_layout`, `wave3/pn_render`,
//! `wave3/pn_platform`, `wave3/pn_diff`, `wave3/pn_web`, `wave3/pn_sbc`, and `wave3/pn_shell`,
//! linked under `--features link-wave3`).

macro_rules! define_sn_result {
    ($res_name:ident, $union_name:ident, $ok_ty:ty) => {
        #[repr(C)]
        #[derive(Clone, Copy)]
        pub union $union_name {
            pub ok: $ok_ty,
            pub err: u64,
        }

        #[repr(C)]
        #[derive(Clone, Copy)]
        pub struct $res_name {
            pub is_ok: u8,
            pub data: $union_name,
        }

        impl $res_name {
            /// Converts the C11 tagged union result into a safe Rust `Result`.
            pub fn into_result(self) -> Result<$ok_ty, u64> {
                if self.is_ok != 0 {
                    // SAFETY: `is_ok != 0` guarantees the `ok` variant is active.
                    #[allow(unsafe_code)]
                    Ok(unsafe { self.data.ok })
                } else {
                    // SAFETY: `is_ok == 0` guarantees the `err` variant is active.
                    #[allow(unsafe_code)]
                    Err(unsafe { self.data.err })
                }
            }
        }
    };
}

mod asserts;
mod types;

pub use types::*;

/// Safe Rust wrappers over `wave3/pn_seam` (`libprangri_wave3.a`).
#[cfg(feature = "link-wave3")]
pub mod seam;

/// Safe Rust wrappers over `wave3/pn_core` (`libprangri_wave3.a`).
#[cfg(feature = "link-wave3")]
pub mod core;

/// Safe Rust wrappers over `wave3/pn_widgets` (`libprangri_wave3.a`).
#[cfg(feature = "link-wave3")]
pub mod widgets;

/// Safe Rust wrappers over `wave3/pn_layout` (`libprangri_wave3.a`).
#[cfg(feature = "link-wave3")]
pub mod layout;

/// Safe Rust wrappers over `wave3/pn_render` (`libprangri_wave3.a`).
#[cfg(feature = "link-wave3")]
pub mod render;

/// Safe Rust wrappers over `wave3/pn_platform` (`libprangri_wave3.a`).
#[cfg(feature = "link-wave3")]
pub mod platform;

/// Safe Rust wrappers over `wave3/pn_diff` (`libprangri_wave3.a`).
#[cfg(feature = "link-wave3")]
pub mod diff;

/// Safe Rust wrappers over `wave3/pn_web` (`libprangri_wave3.a`).
#[cfg(feature = "link-wave3")]
pub mod web;

/// Safe Rust wrappers over `wave3/pn_sbc` (`libprangri_wave3.a`).
#[cfg(feature = "link-wave3")]
pub mod sbc;

/// Safe Rust wrappers over `wave3/pn_shell` (`libprangri_wave3.a`).
#[cfg(feature = "link-wave3")]
pub mod shell;
