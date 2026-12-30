//! `#[repr(C)]` mirrors of `crates/pn-ffi/abi/pn_host.h` (`PN_HOST_ABI_VERSION = 1u`)
//! with fail-closed vtable validation, `catch_unwind` callback shims, and `FfiFaultRing`
//! circuit-breaker integration (`ADR-0015`).

#![deny(unsafe_code)]

use core::ffi::c_void;
use core::mem::{align_of, offset_of, size_of};
use std::panic::{AssertUnwindSafe, UnwindSafe, catch_unwind};

use crate::SRX_FFI_PANIC_STATUS;
use crate::fault_ring::{
    FfiFaultKind, FfiFaultRing, LEAF_A11Y, LEAF_CLIPBOARD, LEAF_GLYPH, LEAF_IME, LEAF_PRESENT,
    LEAF_WAKE,
};

mod bridge;

/// Canonical six-surface host ABI version matching `crates/pn-ffi/abi/pn_host.h`.
pub const PN_HOST_ABI_VERSION: u32 = 1;

/// Maximum display-list operations accepted across the FFI boundary (`PN-ASSURE-04`).
pub const MAX_FFI_DISPLAY_OPS: usize = 65_536;

/// Maximum linear surface dimension in pixels accepted across the FFI boundary (`PN-ASSURE-04`).
pub const MAX_FFI_SURFACE_DIM_PX: u32 = 16_384;

/// Maximum shelf-packed `R8` glyph atlas upload size in bytes (`16 MiB`, `PN-ASSURE-04`).
pub const MAX_FFI_GLYPH_ATLAS_BYTES: usize = 16 * 1024 * 1024;

/// Maximum UTF-8 clipboard payload accepted across the FFI boundary (`1 MiB`, `PN-ASSURE-04`).
pub const MAX_HOST_CLIPBOARD_BYTES: usize = 1_048_576;

/// Matches `pn_core::is_unsafe_ui_char` minus `\n`, `\r`, `\t`, and VS16 (`\u{FE0F}`).
fn is_disallowed_clipboard_char(ch: char) -> bool {
    if ch.is_control() && !matches!(ch, '\n' | '\r' | '\t') {
        return true;
    }
    matches!(
        ch,
        '\u{00AD}'
            | '\u{034F}'
            | '\u{0600}'..='\u{0605}'
            | '\u{061C}'
            | '\u{06DD}'
            | '\u{070F}'
            | '\u{0890}'..='\u{0891}'
            | '\u{08E2}'
            | '\u{115F}'..='\u{1160}'
            | '\u{17B4}'..='\u{17B5}'
            | '\u{180B}'..='\u{180E}'
            | '\u{200B}'..='\u{200F}'
            | '\u{2028}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}'
            | '\u{3164}'
            | '\u{FE00}'..='\u{FE0E}'
            | '\u{FEFF}'
            | '\u{FFA0}'
            | '\u{FFF9}'..='\u{FFFB}'
            | '\u{1BCA0}'..='\u{1BCA3}'
            | '\u{1D173}'..='\u{1D17A}'
            | '\u{E0000}'..='\u{E007F}'
            | '\u{E0100}'..='\u{E01EF}'
    )
}

/// Fail-closed errors emitted by `PN-ASSURE-04` boundary cap validators.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FfiBoundaryError {
    DisplayListTooLarge { ops: usize, max: usize },
    SurfaceDimInvalid { width_px: u32, height_px: u32 },
    SurfaceBytesOverflow,
    GlyphAtlasTooLarge { bytes: usize, max: usize },
    GlyphAtlasLenMismatch { expected: usize, actual: usize },
}

impl core::fmt::Display for FfiBoundaryError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::DisplayListTooLarge { ops, max } => {
                write!(
                    f,
                    "display list ops {ops} exceed MAX_FFI_DISPLAY_OPS ({max})"
                )
            }
            Self::SurfaceDimInvalid {
                width_px,
                height_px,
            } => write!(f, "surface dimensions {width_px}x{height_px} out of range"),
            Self::SurfaceBytesOverflow => f.write_str("surface byte size overflow"),
            Self::GlyphAtlasTooLarge { bytes, max } => {
                write!(
                    f,
                    "glyph atlas size {bytes} exceeds MAX_FFI_GLYPH_ATLAS_BYTES ({max})"
                )
            }
            Self::GlyphAtlasLenMismatch { expected, actual } => {
                write!(
                    f,
                    "glyph atlas length mismatch: expected {expected}, got {actual}"
                )
            }
        }
    }
}

/// Validates display-list op count and logs violations into `FfiFaultRing` (`PN-ASSURE-04`).
pub fn validate_display_list_cap(
    op_count: usize,
    ring: &mut FfiFaultRing,
    now_ms: u64,
) -> Result<(), FfiBoundaryError> {
    if op_count > MAX_FFI_DISPLAY_OPS {
        ring.record(
            LEAF_PRESENT,
            FfiFaultKind::BufferTooSmall,
            1,
            u32::try_from(op_count).unwrap_or(u32::MAX),
            now_ms,
        );
        return Err(FfiBoundaryError::DisplayListTooLarge {
            ops: op_count,
            max: MAX_FFI_DISPLAY_OPS,
        });
    }
    Ok(())
}

/// Validates RGBA linear surface dimensions and returns checked byte size (`PN-ASSURE-04`).
pub fn validate_surface_dims_rgba(
    width_px: u32,
    height_px: u32,
    ring: &mut FfiFaultRing,
    now_ms: u64,
) -> Result<usize, FfiBoundaryError> {
    if width_px == 0
        || height_px == 0
        || width_px > MAX_FFI_SURFACE_DIM_PX
        || height_px > MAX_FFI_SURFACE_DIM_PX
    {
        ring.record(
            LEAF_PRESENT,
            FfiFaultKind::BufferTooSmall,
            2,
            width_px.max(height_px),
            now_ms,
        );
        return Err(FfiBoundaryError::SurfaceDimInvalid {
            width_px,
            height_px,
        });
    }
    let bytes = usize::try_from(width_px)
        .ok()
        .and_then(|w| {
            usize::try_from(height_px)
                .ok()
                .and_then(|h| w.checked_mul(h))
        })
        .and_then(|px| px.checked_mul(4));
    let Some(total_bytes) = bytes else {
        ring.record(LEAF_PRESENT, FfiFaultKind::BufferTooSmall, 3, 0, now_ms);
        return Err(FfiBoundaryError::SurfaceBytesOverflow);
    };
    Ok(total_bytes)
}

/// Validates shelf-packed `R8` glyph atlas upload bounds into `FfiFaultRing` (`PN-ASSURE-04`).
pub fn validate_glyph_atlas_upload_r8(
    width_px: u32,
    height_px: u32,
    data_len: usize,
    ring: &mut FfiFaultRing,
    now_ms: u64,
) -> Result<usize, FfiBoundaryError> {
    if width_px == 0
        || height_px == 0
        || width_px > MAX_FFI_SURFACE_DIM_PX
        || height_px > MAX_FFI_SURFACE_DIM_PX
    {
        ring.record(
            LEAF_GLYPH,
            FfiFaultKind::BufferTooSmall,
            4,
            width_px.max(height_px),
            now_ms,
        );
        return Err(FfiBoundaryError::SurfaceDimInvalid {
            width_px,
            height_px,
        });
    }
    let Some(expected) = usize::try_from(width_px).ok().and_then(|w| {
        usize::try_from(height_px)
            .ok()
            .and_then(|h| w.checked_mul(h))
    }) else {
        ring.record(LEAF_GLYPH, FfiFaultKind::BufferTooSmall, 5, 0, now_ms);
        return Err(FfiBoundaryError::SurfaceBytesOverflow);
    };
    if expected > MAX_FFI_GLYPH_ATLAS_BYTES {
        ring.record(
            LEAF_GLYPH,
            FfiFaultKind::BufferTooSmall,
            6,
            u32::try_from(expected).unwrap_or(u32::MAX),
            now_ms,
        );
        return Err(FfiBoundaryError::GlyphAtlasTooLarge {
            bytes: expected,
            max: MAX_FFI_GLYPH_ATLAS_BYTES,
        });
    }
    if data_len != expected {
        ring.record(
            LEAF_GLYPH,
            FfiFaultKind::BufferTooSmall,
            7,
            u32::try_from(data_len).unwrap_or(u32::MAX),
            now_ms,
        );
        return Err(FfiBoundaryError::GlyphAtlasLenMismatch {
            expected,
            actual: data_len,
        });
    }
    Ok(expected)
}

/// Status code returned by host vtable functions on success.
pub const PN_HOST_OK: u32 = 0;

/// Maximum linear surface width accepted across host ABI boundaries (`pn-render` parity).
pub const MAX_HOST_SURFACE_WIDTH_PX: u32 = 3_840;

/// Maximum linear surface height accepted across host ABI boundaries (`pn-render` parity).
pub const MAX_HOST_SURFACE_HEIGHT_PX: u32 = 2_160;

/// Maximum `RGBA8` frame byte size accepted across host ABI boundaries (`4K`).
pub const MAX_HOST_SURFACE_RGBA_BYTES: usize =
    (MAX_HOST_SURFACE_WIDTH_PX as usize) * (MAX_HOST_SURFACE_HEIGHT_PX as usize) * 4;

/// Maximum display-list operation count accepted across host ABI boundaries (`pn-core` parity).
pub const MAX_HOST_DISPLAY_OPS: usize = 65_536;

/// Maximum edge dimension in pixels for one shelf-packed `R8` glyph atlas page (`pn-render` parity).
pub const MAX_HOST_GLYPH_ATLAS_PAGE_DIM: u16 = 512;

/// Maximum byte size for one shelf-packed `R8` glyph atlas upload (`512 x 512`).
pub const MAX_HOST_GLYPH_UPLOAD_BYTES: usize =
    (MAX_HOST_GLYPH_ATLAS_PAGE_DIM as usize) * (MAX_HOST_GLYPH_ATLAS_PAGE_DIM as usize);

/// Maximum total byte size across all `R8` glyph atlas pages (`4 x 512 x 512`).
pub const MAX_HOST_GLYPH_ATLAS_BYTES: usize = MAX_HOST_GLYPH_UPLOAD_BYTES * 4;

/// Maximum UTF-8 JSON byte length accepted for one accessibility update.
pub const MAX_HOST_A11Y_UPDATE_BYTES: usize = 65_536;

/// Canonical six-surface target classification matching `pn_SurfaceKind_t`.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PnSurfaceKind {
    Desktop = 0,
    Web = 1,
    Mobile = 2,
    Tablet = 3,
    Tv10ft = 4,
    Sbc512MiB = 5,
}

/// Fixed 32-byte `#[repr(C)]` surface descriptor matching `pn_SurfaceDescriptorV1_t`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PnSurfaceDescriptorV1 {
    pub kind: u8,
    pub flags: u8,
    pub scale_q8: u16,
    pub width_px: u32,
    pub height_px: u32,
    pub refresh_hz_q8: u16,
    pub reserved: u16,
    pub inset_top_px: u16,
    pub inset_right_px: u16,
    pub inset_bottom_px: u16,
    pub inset_left_px: u16,
    pub surface_epoch: u64,
}

impl PnSurfaceDescriptorV1 {
    /// Constructs a validated descriptor with zero insets and `60 Hz` refresh rate.
    #[must_use]
    pub const fn new(kind: PnSurfaceKind, width_px: u32, height_px: u32, scale_q8: u16) -> Self {
        Self {
            kind: kind as u8,
            flags: 0,
            scale_q8,
            width_px,
            height_px,
            refresh_hz_q8: 60 * 256,
            reserved: 0,
            inset_top_px: 0,
            inset_right_px: 0,
            inset_bottom_px: 0,
            inset_left_px: 0,
            surface_epoch: 1,
        }
    }

    /// Returns the typed [`PnSurfaceKind`] if `self.kind` is a valid discriminant.
    #[must_use]
    pub const fn surface_kind(self) -> Option<PnSurfaceKind> {
        match self.kind {
            0 => Some(PnSurfaceKind::Desktop),
            1 => Some(PnSurfaceKind::Web),
            2 => Some(PnSurfaceKind::Mobile),
            3 => Some(PnSurfaceKind::Tablet),
            4 => Some(PnSurfaceKind::Tv10ft),
            5 => Some(PnSurfaceKind::Sbc512MiB),
            _ => None,
        }
    }

    /// Validates surface kind, linear dimensions, and scale factor fail-closed (`PN-ASSURE-04`).
    pub fn validate_bounds(
        &self,
        ring: &mut FfiFaultRing,
        now_ms: u64,
    ) -> Result<(), FfiFaultKind> {
        if self.surface_kind().is_none() {
            ring.record(
                LEAF_PRESENT,
                FfiFaultKind::AbiMismatch,
                u32::from(self.kind),
                5,
                now_ms,
            );
            return Err(FfiFaultKind::AbiMismatch);
        }
        if self.width_px == 0
            || self.height_px == 0
            || self.width_px > MAX_HOST_SURFACE_WIDTH_PX
            || self.height_px > MAX_HOST_SURFACE_HEIGHT_PX
        {
            ring.record(
                LEAF_PRESENT,
                FfiFaultKind::BufferTooSmall,
                self.width_px,
                self.height_px,
                now_ms,
            );
            return Err(FfiFaultKind::BufferTooSmall);
        }
        if self.scale_q8 == 0 {
            ring.record(LEAF_PRESENT, FfiFaultKind::AbiMismatch, 0, 256, now_ms);
            return Err(FfiFaultKind::AbiMismatch);
        }
        Ok(())
    }
}

/// Function-pointer signature for `pn_OsLeafVtableV1_t.present_rgba`.
pub type PresentRgbaFn = unsafe extern "C" fn(*mut c_void, *const u8, u32, u32) -> u32;
/// Function-pointer signature for `pn_OsLeafVtableV1_t.request_wake`.
pub type RequestWakeFn = unsafe extern "C" fn(*mut c_void, u64) -> u32;
/// Function-pointer signature for `pn_OsLeafVtableV1_t.query_ime_rect`.
pub type QueryImeRectFn = unsafe extern "C" fn(*mut c_void, *mut i32) -> u32;
/// Function-pointer signature for `pn_OsLeafVtableV1_t.push_a11y_update`.
pub type PushA11yUpdateFn = unsafe extern "C" fn(*mut c_void, *const u8, u32) -> u32;
/// Function-pointer signature for `pn_OsLeafVtableV1_t.rasterize_glyph`.
pub type RasterizeGlyphFn =
    unsafe extern "C" fn(*mut c_void, u32, u16, u16, *mut u8, u32, *mut u16) -> u32;
/// Function-pointer signature for `pn_OsLeafVtableV1_t.read_clipboard_sanitized`.
pub type ReadClipboardSanitizedFn =
    unsafe extern "C" fn(*mut c_void, *mut u8, u32, *mut u32) -> u32;

/// Host OS leaf vtable matching `pn_OsLeafVtableV1_t` (`8 + 7 * size_of::<*const c_void>()`).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct PnOsLeafVtableV1 {
    pub struct_size: u32,
    pub abi_version: u32,
    pub user_ctx: *mut c_void,
    pub present_rgba: Option<PresentRgbaFn>,
    pub request_wake: Option<RequestWakeFn>,
    pub query_ime_rect: Option<QueryImeRectFn>,
    pub push_a11y_update: Option<PushA11yUpdateFn>,
    pub rasterize_glyph: Option<RasterizeGlyphFn>,
    pub read_clipboard_sanitized: Option<ReadClipboardSanitizedFn>,
}

impl PnOsLeafVtableV1 {
    /// Constructs an empty versioned vtable with zeroed optional callbacks.
    #[must_use]
    pub const fn empty(user_ctx: *mut c_void) -> Self {
        Self {
            struct_size: size_of::<Self>() as u32,
            abi_version: PN_HOST_ABI_VERSION,
            user_ctx,
            present_rgba: None,
            request_wake: None,
            query_ime_rect: None,
            push_a11y_update: None,
            rasterize_glyph: None,
            read_clipboard_sanitized: None,
        }
    }
}

const _: () = {
    let ptr = size_of::<*const c_void>();
    assert!(size_of::<PnSurfaceDescriptorV1>() == 32);
    assert!(offset_of!(PnSurfaceDescriptorV1, kind) == 0);
    assert!(offset_of!(PnSurfaceDescriptorV1, flags) == 1);
    assert!(offset_of!(PnSurfaceDescriptorV1, scale_q8) == 2);
    assert!(offset_of!(PnSurfaceDescriptorV1, width_px) == 4);
    assert!(offset_of!(PnSurfaceDescriptorV1, height_px) == 8);
    assert!(offset_of!(PnSurfaceDescriptorV1, refresh_hz_q8) == 12);
    assert!(offset_of!(PnSurfaceDescriptorV1, reserved) == 14);
    assert!(offset_of!(PnSurfaceDescriptorV1, inset_top_px) == 16);
    assert!(offset_of!(PnSurfaceDescriptorV1, inset_right_px) == 18);
    assert!(offset_of!(PnSurfaceDescriptorV1, inset_bottom_px) == 20);
    assert!(offset_of!(PnSurfaceDescriptorV1, inset_left_px) == 22);
    assert!(offset_of!(PnSurfaceDescriptorV1, surface_epoch) == 24);

    assert!(size_of::<PnOsLeafVtableV1>() == 8 + 7 * ptr);
    assert!(offset_of!(PnOsLeafVtableV1, struct_size) == 0);
    assert!(offset_of!(PnOsLeafVtableV1, abi_version) == 4);
    assert!(offset_of!(PnOsLeafVtableV1, user_ctx) == 8);
    assert!(offset_of!(PnOsLeafVtableV1, present_rgba) == 8 + ptr);
    assert!(offset_of!(PnOsLeafVtableV1, request_wake) == 8 + 2 * ptr);
    assert!(offset_of!(PnOsLeafVtableV1, query_ime_rect) == 8 + 3 * ptr);
    assert!(offset_of!(PnOsLeafVtableV1, push_a11y_update) == 8 + 4 * ptr);
    assert!(offset_of!(PnOsLeafVtableV1, rasterize_glyph) == 8 + 5 * ptr);
    assert!(offset_of!(PnOsLeafVtableV1, read_clipboard_sanitized) == 8 + 6 * ptr);
};

/// Validates `abi_version` and `struct_size` fail-closed before calling any vtable callback.
pub fn validate_vtable(
    vtable: &PnOsLeafVtableV1,
    ring: &mut FfiFaultRing,
    now_ms: u64,
) -> Result<(), FfiFaultKind> {
    if vtable.abi_version != PN_HOST_ABI_VERSION {
        ring.record(
            LEAF_PRESENT,
            FfiFaultKind::AbiMismatch,
            vtable.abi_version,
            PN_HOST_ABI_VERSION,
            now_ms,
        );
        return Err(FfiFaultKind::AbiMismatch);
    }
    let expected = size_of::<PnOsLeafVtableV1>() as u32;
    if vtable.struct_size < expected {
        ring.record(
            LEAF_PRESENT,
            FfiFaultKind::AbiMismatch,
            vtable.struct_size,
            expected,
            now_ms,
        );
        return Err(FfiFaultKind::AbiMismatch);
    }
    Ok(())
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct PnVtableHeader {
    struct_size: u32,
    abi_version: u32,
}

const _: () = {
    assert!(size_of::<PnVtableHeader>() == 8);
    assert!(offset_of!(PnVtableHeader, struct_size) == 0);
    assert!(offset_of!(PnVtableHeader, abi_version) == 4);
    assert!(align_of::<PnVtableHeader>() <= align_of::<PnOsLeafVtableV1>());
};

/// Validates a nullable raw C vtable pointer fail-closed and copies it by value.
///
/// Reads only the 8-byte `(struct_size, abi_version)` header until both fields pass validation,
/// so truncated or older vtables never trigger an out-of-bounds read.
///
/// # Safety
/// If `ptr` is non-null, it must be valid for reading at least the 8-byte header
/// (`struct_size`, `abi_version`), and when `struct_size >= size_of::<PnOsLeafVtableV1>()`,
/// readable for the full `PnOsLeafVtableV1`.
#[allow(unsafe_code)]
pub unsafe fn validate_vtable_ptr(
    ptr: *const PnOsLeafVtableV1,
    ring: &mut FfiFaultRing,
    now_ms: u64,
) -> Result<PnOsLeafVtableV1, FfiFaultKind> {
    if ptr.is_null() {
        ring.record(LEAF_PRESENT, FfiFaultKind::NullPointer, 0, 0, now_ms);
        return Err(FfiFaultKind::NullPointer);
    }
    if !ptr.is_aligned() {
        ring.record(
            LEAF_PRESENT,
            FfiFaultKind::AbiMismatch,
            0,
            align_of::<PnOsLeafVtableV1>() as u32,
            now_ms,
        );
        return Err(FfiFaultKind::AbiMismatch);
    }
    // SAFETY: `ptr` is non-null and aligned for `PnOsLeafVtableV1` (and thus `PnVtableHeader`).
    // Caller guarantees at least the 8-byte header is readable.
    let header = unsafe { *ptr.cast::<PnVtableHeader>() };
    if header.abi_version != PN_HOST_ABI_VERSION {
        ring.record(
            LEAF_PRESENT,
            FfiFaultKind::AbiMismatch,
            header.abi_version,
            PN_HOST_ABI_VERSION,
            now_ms,
        );
        return Err(FfiFaultKind::AbiMismatch);
    }
    let expected = size_of::<PnOsLeafVtableV1>() as u32;
    if header.struct_size < expected {
        ring.record(
            LEAF_PRESENT,
            FfiFaultKind::AbiMismatch,
            header.struct_size,
            expected,
            now_ms,
        );
        return Err(FfiFaultKind::AbiMismatch);
    }
    // SAFETY: Header validation proved `header.struct_size >= size_of::<PnOsLeafVtableV1>()`
    // and pointer alignment was checked above.
    let vtable = unsafe { *ptr };
    validate_vtable(&vtable, ring, now_ms)?;
    Ok(vtable)
}

fn invoke_host_callback_raw<F>(ring: &mut FfiFaultRing, leaf_id: u32, now_ms: u64, f: F) -> u32
where
    F: FnOnce() -> u32 + UnwindSafe,
{
    if ring.is_breaker_open(leaf_id) {
        return SRX_FFI_PANIC_STATUS;
    }
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(PN_HOST_OK) => PN_HOST_OK,
        Ok(status) => {
            ring.record(leaf_id, FfiFaultKind::HostError, status, 0, now_ms);
            status
        }
        Err(_) => {
            crate::trampoline::record_ffi_panic();
            ring.record(
                leaf_id,
                FfiFaultKind::CallbackPanic,
                SRX_FFI_PANIC_STATUS,
                0,
                now_ms,
            );
            SRX_FFI_PANIC_STATUS
        }
    }
}

/// Runs a host callback inside `catch_unwind` and logs panics or host errors into `ring`.
pub fn invoke_host_callback<F>(ring: &mut FfiFaultRing, leaf_id: u32, now_ms: u64, f: F) -> u32
where
    F: FnOnce() -> u32 + UnwindSafe,
{
    let status = invoke_host_callback_raw(ring, leaf_id, now_ms, f);
    if status == PN_HOST_OK {
        ring.record_success(leaf_id);
    }
    status
}

/// Validated `OsLeaf` bridge pairing a copied `PnOsLeafVtableV1` with an [`FfiFaultRing`].
#[derive(Clone, Debug)]
pub struct OsLeafBridgeV1 {
    vtable: PnOsLeafVtableV1,
    ring: FfiFaultRing,
}

const fn status_to_result(status: u32) -> Result<(), FfiFaultKind> {
    if status == PN_HOST_OK {
        Ok(())
    } else if status == SRX_FFI_PANIC_STATUS {
        Err(FfiFaultKind::CallbackPanic)
    } else {
        Err(FfiFaultKind::HostError)
    }
}

#[cfg(test)]
mod tests;
