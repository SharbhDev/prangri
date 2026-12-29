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

impl OsLeafBridgeV1 {
    /// Validates `vtable` and constructs a bridge backed by a fresh [`FfiFaultRing`].
    pub fn new(
        vtable: PnOsLeafVtableV1,
        now_ms: u64,
    ) -> Result<(Self, FfiFaultRing), FfiFaultKind> {
        let mut ring = FfiFaultRing::new();
        validate_vtable(&vtable, &mut ring, now_ms)?;
        Ok((
            Self {
                vtable,
                ring: FfiFaultRing::new(),
            },
            ring,
        ))
    }

    /// Borrows the bridge's [`FfiFaultRing`].
    #[must_use]
    pub const fn fault_ring(&self) -> &FfiFaultRing {
        &self.ring
    }

    /// Mutably borrows the bridge's [`FfiFaultRing`].
    pub fn fault_ring_mut(&mut self) -> &mut FfiFaultRing {
        &mut self.ring
    }

    /// Copies the validated vtable.
    #[must_use]
    pub const fn vtable(&self) -> PnOsLeafVtableV1 {
        self.vtable
    }

    /// Validates a display-list operation count fail-closed (`PN-ASSURE-04`).
    pub fn validate_display_list_ops(
        &mut self,
        op_count: usize,
        now_ms: u64,
    ) -> Result<(), FfiFaultKind> {
        if op_count > MAX_HOST_DISPLAY_OPS {
            self.ring.record(
                LEAF_PRESENT,
                FfiFaultKind::BufferTooSmall,
                u32::try_from(op_count).unwrap_or(u32::MAX),
                MAX_HOST_DISPLAY_OPS as u32,
                now_ms,
            );
            return Err(FfiFaultKind::BufferTooSmall);
        }
        Ok(())
    }

    /// Validates one `R8` glyph atlas page upload fail-closed (`PN-ASSURE-04`).
    pub fn validate_glyph_atlas_upload(
        &mut self,
        width_px: u16,
        height_px: u16,
        r8_bytes: usize,
        now_ms: u64,
    ) -> Result<(), FfiFaultKind> {
        let expected = usize::from(width_px).saturating_mul(usize::from(height_px));
        if width_px == 0
            || height_px == 0
            || width_px > MAX_HOST_GLYPH_ATLAS_PAGE_DIM
            || height_px > MAX_HOST_GLYPH_ATLAS_PAGE_DIM
            || expected != r8_bytes
            || r8_bytes > MAX_HOST_GLYPH_UPLOAD_BYTES
        {
            self.ring.record(
                LEAF_GLYPH,
                FfiFaultKind::BufferTooSmall,
                u32::try_from(r8_bytes).unwrap_or(u32::MAX),
                MAX_HOST_GLYPH_UPLOAD_BYTES as u32,
                now_ms,
            );
            return Err(FfiFaultKind::BufferTooSmall);
        }
        Ok(())
    }

    /// Validates cumulative `R8` glyph atlas storage fail-closed (`PN-ASSURE-04`).
    pub fn validate_glyph_atlas_total_bytes(
        &mut self,
        total_bytes: usize,
        now_ms: u64,
    ) -> Result<(), FfiFaultKind> {
        if total_bytes > MAX_HOST_GLYPH_ATLAS_BYTES {
            self.ring.record(
                LEAF_GLYPH,
                FfiFaultKind::BufferTooSmall,
                u32::try_from(total_bytes).unwrap_or(u32::MAX),
                MAX_HOST_GLYPH_ATLAS_BYTES as u32,
                now_ms,
            );
            return Err(FfiFaultKind::BufferTooSmall);
        }
        Ok(())
    }

    /// Calls `present_rgba` if wired and `LEAF_PRESENT` breaker is closed.
    #[allow(unsafe_code)]
    pub fn present_rgba(
        &mut self,
        rgba: &[u8],
        stride: u32,
        now_ms: u64,
    ) -> Result<(), FfiFaultKind> {
        if self.ring.is_breaker_open(LEAF_PRESENT) {
            return Err(FfiFaultKind::HostError);
        }
        let Some(cb) = self.vtable.present_rgba else {
            self.ring
                .record(LEAF_PRESENT, FfiFaultKind::NullPointer, 0, 0, now_ms);
            return Err(FfiFaultKind::NullPointer);
        };
        let stride_usize = stride as usize;
        let max_stride = MAX_HOST_SURFACE_WIDTH_PX.saturating_mul(4);
        if rgba.is_empty()
            || rgba.len() > MAX_HOST_SURFACE_RGBA_BYTES
            || stride == 0
            || !stride.is_multiple_of(4)
            || stride > max_stride
            || !rgba.len().is_multiple_of(stride_usize)
            || (rgba.len() / stride_usize) > (MAX_HOST_SURFACE_HEIGHT_PX as usize)
        {
            self.ring.record(
                LEAF_PRESENT,
                FfiFaultKind::BufferTooSmall,
                u32::try_from(rgba.len()).unwrap_or(u32::MAX),
                stride,
                now_ms,
            );
            return Err(FfiFaultKind::BufferTooSmall);
        }
        let Ok(len_u32) = u32::try_from(rgba.len()) else {
            self.ring
                .record(LEAF_PRESENT, FfiFaultKind::BufferTooSmall, 0, 0, now_ms);
            return Err(FfiFaultKind::BufferTooSmall);
        };
        let ctx = self.vtable.user_ctx;
        let ptr = rgba.as_ptr();
        let status = invoke_host_callback(&mut self.ring, LEAF_PRESENT, now_ms, || {
            // SAFETY: `ptr` borrows `rgba` for `len_u32` bytes strictly during this synchronous call.
            unsafe { cb(ctx, ptr, len_u32, stride) }
        });
        status_to_result(status)
    }

    /// Calls `request_wake` if wired and `LEAF_WAKE` breaker is closed.
    #[allow(unsafe_code)]
    pub fn request_wake(&mut self, deadline_us: u64, now_ms: u64) -> Result<(), FfiFaultKind> {
        if self.ring.is_breaker_open(LEAF_WAKE) {
            return Err(FfiFaultKind::HostError);
        }
        let Some(cb) = self.vtable.request_wake else {
            self.ring
                .record(LEAF_WAKE, FfiFaultKind::NullPointer, 0, 0, now_ms);
            return Err(FfiFaultKind::NullPointer);
        };
        let ctx = self.vtable.user_ctx;
        let status = invoke_host_callback(&mut self.ring, LEAF_WAKE, now_ms, || {
            // SAFETY: Host callback receives its own opaque `ctx` and scalar `deadline_us`.
            unsafe { cb(ctx, deadline_us) }
        });
        status_to_result(status)
    }

    /// Calls `query_ime_rect` if wired and `LEAF_IME` breaker is closed.
    #[allow(unsafe_code)]
    pub fn query_ime_rect(&mut self, now_ms: u64) -> Result<[i32; 4], FfiFaultKind> {
        if self.ring.is_breaker_open(LEAF_IME) {
            return Err(FfiFaultKind::HostError);
        }
        let Some(cb) = self.vtable.query_ime_rect else {
            self.ring
                .record(LEAF_IME, FfiFaultKind::NullPointer, 0, 0, now_ms);
            return Err(FfiFaultKind::NullPointer);
        };
        let ctx = self.vtable.user_ctx;
        let mut xywh = [0i32; 4];
        let out_ptr = xywh.as_mut_ptr();
        let status = invoke_host_callback(&mut self.ring, LEAF_IME, now_ms, || {
            // SAFETY: `out_ptr` points to a 4-element `i32` stack buffer valid for the call.
            unsafe { cb(ctx, out_ptr) }
        });
        status_to_result(status)?;
        Ok(xywh)
    }

    /// Calls `push_a11y_update` if wired and `LEAF_A11Y` breaker is closed.
    #[allow(unsafe_code)]
    pub fn push_a11y_update(&mut self, utf8_json: &str, now_ms: u64) -> Result<(), FfiFaultKind> {
        if self.ring.is_breaker_open(LEAF_A11Y) {
            return Err(FfiFaultKind::HostError);
        }
        let Some(cb) = self.vtable.push_a11y_update else {
            self.ring
                .record(LEAF_A11Y, FfiFaultKind::NullPointer, 0, 0, now_ms);
            return Err(FfiFaultKind::NullPointer);
        };
        if utf8_json.len() > MAX_HOST_A11Y_UPDATE_BYTES {
            self.ring.record(
                LEAF_A11Y,
                FfiFaultKind::BufferTooSmall,
                u32::try_from(utf8_json.len()).unwrap_or(u32::MAX),
                MAX_HOST_A11Y_UPDATE_BYTES as u32,
                now_ms,
            );
            return Err(FfiFaultKind::BufferTooSmall);
        }
        let Ok(len_u32) = u32::try_from(utf8_json.len()) else {
            self.ring
                .record(LEAF_A11Y, FfiFaultKind::BufferTooSmall, 0, 0, now_ms);
            return Err(FfiFaultKind::BufferTooSmall);
        };
        let ctx = self.vtable.user_ctx;
        let ptr = utf8_json.as_ptr();
        let status = invoke_host_callback(&mut self.ring, LEAF_A11Y, now_ms, || {
            // SAFETY: `ptr` borrows valid UTF-8 `utf8_json` for `len_u32` bytes during this call.
            unsafe { cb(ctx, ptr, len_u32) }
        });
        status_to_result(status)
    }

    /// Calls `rasterize_glyph` into caller-owned `dst_r8` and validates returned dimensions.
    #[allow(unsafe_code)]
    pub fn rasterize_glyph(
        &mut self,
        codepoint: u32,
        px_q4: u16,
        scale_q8: u16,
        dst_r8: &mut [u8],
        now_ms: u64,
    ) -> Result<[u16; 4], FfiFaultKind> {
        if self.ring.is_breaker_open(LEAF_GLYPH) {
            return Err(FfiFaultKind::HostError);
        }
        let Some(cb) = self.vtable.rasterize_glyph else {
            self.ring
                .record(LEAF_GLYPH, FfiFaultKind::NullPointer, 0, 0, now_ms);
            return Err(FfiFaultKind::NullPointer);
        };
        if dst_r8.len() > MAX_HOST_GLYPH_UPLOAD_BYTES {
            self.ring.record(
                LEAF_GLYPH,
                FfiFaultKind::BufferTooSmall,
                u32::try_from(dst_r8.len()).unwrap_or(u32::MAX),
                MAX_HOST_GLYPH_UPLOAD_BYTES as u32,
                now_ms,
            );
            return Err(FfiFaultKind::BufferTooSmall);
        }
        let Ok(cap_u32) = u32::try_from(dst_r8.len()) else {
            self.ring
                .record(LEAF_GLYPH, FfiFaultKind::BufferTooSmall, 0, 0, now_ms);
            return Err(FfiFaultKind::BufferTooSmall);
        };
        let ctx = self.vtable.user_ctx;
        let dst_ptr = dst_r8.as_mut_ptr();
        let mut wh4 = [0u16; 4];
        let wh_ptr = wh4.as_mut_ptr();
        let status = invoke_host_callback_raw(&mut self.ring, LEAF_GLYPH, now_ms, || {
            // SAFETY: `dst_ptr` is writable for `cap_u32` bytes and `wh_ptr` for 4 `u16` values.
            unsafe { cb(ctx, codepoint, px_q4, scale_q8, dst_ptr, cap_u32, wh_ptr) }
        });
        status_to_result(status)?;
        let needed = usize::from(wh4[0]).saturating_mul(usize::from(wh4[1]));
        if wh4[0] > MAX_HOST_GLYPH_ATLAS_PAGE_DIM
            || wh4[1] > MAX_HOST_GLYPH_ATLAS_PAGE_DIM
            || needed > dst_r8.len()
            || needed > MAX_HOST_GLYPH_UPLOAD_BYTES
        {
            self.ring.record(
                LEAF_GLYPH,
                FfiFaultKind::BufferTooSmall,
                u32::try_from(needed).unwrap_or(u32::MAX),
                dst_r8.len() as u32,
                now_ms,
            );
            return Err(FfiFaultKind::BufferTooSmall);
        }
        self.ring.record_success(LEAF_GLYPH);
        Ok(wh4)
    }

    /// Calls `read_clipboard_sanitized` and validates UTF-8 and returned byte length.
    #[allow(unsafe_code)]
    pub fn read_clipboard_sanitized(
        &mut self,
        dst_utf8: &mut [u8],
        now_ms: u64,
    ) -> Result<usize, FfiFaultKind> {
        if self.ring.is_breaker_open(LEAF_CLIPBOARD) {
            return Err(FfiFaultKind::HostError);
        }
        let Some(cb) = self.vtable.read_clipboard_sanitized else {
            self.ring
                .record(LEAF_CLIPBOARD, FfiFaultKind::NullPointer, 0, 0, now_ms);
            return Err(FfiFaultKind::NullPointer);
        };
        if dst_utf8.len() > MAX_HOST_CLIPBOARD_BYTES {
            self.ring.record(
                LEAF_CLIPBOARD,
                FfiFaultKind::BufferTooSmall,
                u32::try_from(dst_utf8.len()).unwrap_or(u32::MAX),
                MAX_HOST_CLIPBOARD_BYTES as u32,
                now_ms,
            );
            return Err(FfiFaultKind::BufferTooSmall);
        }
        let Ok(cap_u32) = u32::try_from(dst_utf8.len()) else {
            self.ring
                .record(LEAF_CLIPBOARD, FfiFaultKind::BufferTooSmall, 0, 0, now_ms);
            return Err(FfiFaultKind::BufferTooSmall);
        };
        let ctx = self.vtable.user_ctx;
        let dst_ptr = dst_utf8.as_mut_ptr();
        let mut out_len = 0u32;
        let out_ptr = &mut out_len as *mut u32;
        let status = invoke_host_callback_raw(&mut self.ring, LEAF_CLIPBOARD, now_ms, || {
            // SAFETY: `dst_ptr` is writable for `cap_u32` bytes and `out_ptr` points to one `u32`.
            unsafe { cb(ctx, dst_ptr, cap_u32, out_ptr) }
        });
        status_to_result(status)?;
        let len = out_len as usize;
        if len > dst_utf8.len() {
            self.ring.record(
                LEAF_CLIPBOARD,
                FfiFaultKind::BufferTooSmall,
                out_len,
                dst_utf8.len() as u32,
                now_ms,
            );
            return Err(FfiFaultKind::BufferTooSmall);
        }
        if dst_utf8[..len].contains(&0) {
            self.ring.record(
                LEAF_CLIPBOARD,
                FfiFaultKind::InvalidUtf8,
                out_len,
                0,
                now_ms,
            );
            return Err(FfiFaultKind::InvalidUtf8);
        }
        let Ok(text) = core::str::from_utf8(&dst_utf8[..len]) else {
            self.ring.record(
                LEAF_CLIPBOARD,
                FfiFaultKind::InvalidUtf8,
                out_len,
                0,
                now_ms,
            );
            return Err(FfiFaultKind::InvalidUtf8);
        };
        if text.chars().any(is_disallowed_clipboard_char) {
            self.ring.record(
                LEAF_CLIPBOARD,
                FfiFaultKind::InvalidUtf8,
                out_len,
                1,
                now_ms,
            );
            return Err(FfiFaultKind::InvalidUtf8);
        }
        self.ring.record_success(LEAF_CLIPBOARD);
        Ok(len)
    }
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
mod tests {
    use super::*;
    use core::ptr;

    #[allow(unsafe_code)]
    unsafe extern "C" fn ok_present(
        _ctx: *mut c_void,
        _rgba: *const u8,
        len: u32,
        stride: u32,
    ) -> u32 {
        if len == 0 || stride == 0 {
            1
        } else {
            PN_HOST_OK
        }
    }

    #[test]
    fn host_abi_size_and_offset_match_c11_header() {
        let ptr_sz = size_of::<*const c_void>();
        assert_eq!(PN_HOST_ABI_VERSION, 1);
        assert_eq!(size_of::<PnSurfaceDescriptorV1>(), 32);
        assert_eq!(offset_of!(PnSurfaceDescriptorV1, surface_epoch), 24);
        assert_eq!(size_of::<PnOsLeafVtableV1>(), 8 + 7 * ptr_sz);
        assert_eq!(offset_of!(PnOsLeafVtableV1, present_rgba), 8 + ptr_sz);
        assert_eq!(
            offset_of!(PnOsLeafVtableV1, read_clipboard_sanitized),
            8 + 6 * ptr_sz
        );
    }

    #[test]
    fn panicking_callback_returns_sentinel_and_logs_fault() {
        let mut ring = FfiFaultRing::new();
        let status = invoke_host_callback(&mut ring, LEAF_PRESENT, 1_000, || {
            panic!("synthetic host callback panic");
        });
        assert_eq!(status, SRX_FFI_PANIC_STATUS);
        assert_eq!(ring.total_faults(), 1);
        let Some(first) = ring.first_fault() else {
            panic!("panic fault must be recorded");
        };
        assert_eq!(first.kind, FfiFaultKind::CallbackPanic as u8);
        assert_eq!(first.status_code, SRX_FFI_PANIC_STATUS);
        assert_eq!(first.leaf_id, LEAF_PRESENT);
    }

    #[test]
    #[allow(unsafe_code)]
    fn rejects_mismatched_abi_version_or_struct_size() {
        let mut ring = FfiFaultRing::new();

        // SAFETY: Passing null explicitly tests the fail-closed null check.
        let null_res = unsafe { validate_vtable_ptr(ptr::null(), &mut ring, 10) };
        assert!(matches!(null_res, Err(FfiFaultKind::NullPointer)));

        let mut bad_ver = PnOsLeafVtableV1::empty(ptr::null_mut());
        bad_ver.abi_version = 99;
        assert_eq!(
            validate_vtable(&bad_ver, &mut ring, 20),
            Err(FfiFaultKind::AbiMismatch)
        );

        let mut bad_size = PnOsLeafVtableV1::empty(ptr::null_mut());
        bad_size.struct_size = 16;
        assert_eq!(
            validate_vtable(&bad_size, &mut ring, 30),
            Err(FfiFaultKind::AbiMismatch)
        );

        let mut good = PnOsLeafVtableV1::empty(ptr::null_mut());
        good.present_rgba = Some(ok_present);
        let Ok((mut bridge, _)) = OsLeafBridgeV1::new(good, 40) else {
            panic!("valid vtable must initialize bridge");
        };
        assert_eq!(bridge.present_rgba(&[0u8; 16], 16, 50), Ok(()));
    }

    #[test]
    #[allow(unsafe_code)]
    fn validate_vtable_ptr_rejects_truncated_header_without_oob_read() {
        #[repr(C, align(8))]
        struct TruncatedVtableHeader {
            struct_size: u32,
            abi_version: u32,
        }

        let header = TruncatedVtableHeader {
            struct_size: 8,
            abi_version: PN_HOST_ABI_VERSION,
        };
        let mut ring = FfiFaultRing::new();
        let ptr = core::ptr::from_ref(&header).cast::<PnOsLeafVtableV1>();
        // SAFETY: `header` provides the 8-byte `(struct_size, abi_version)` prefix aligned to 8.
        let res = unsafe { validate_vtable_ptr(ptr, &mut ring, 60) };
        assert_eq!(res.err(), Some(FfiFaultKind::AbiMismatch));
        assert_eq!(ring.total_faults(), 1);
        let Some(first) = ring.first_fault() else {
            panic!("truncated vtable fault must be recorded");
        };
        assert_eq!(first.kind, FfiFaultKind::AbiMismatch as u8);
        assert_eq!(first.status_code, 8);
    }

    #[test]
    #[allow(unsafe_code)]
    fn validate_vtable_ptr_rejects_misaligned_pointer() {
        #[repr(C, align(8))]
        struct AlignedBuf([u8; size_of::<PnOsLeafVtableV1>() + 8]);

        let buf = AlignedBuf([0u8; size_of::<PnOsLeafVtableV1>() + 8]);
        let ptr = core::ptr::from_ref(&buf.0[1]).cast::<PnOsLeafVtableV1>();
        let mut ring = FfiFaultRing::new();
        // SAFETY: `validate_vtable_ptr` rejects unaligned pointers before any dereference.
        let res = unsafe { validate_vtable_ptr(ptr, &mut ring, 70) };
        assert_eq!(res.err(), Some(FfiFaultKind::AbiMismatch));
        assert_eq!(ring.total_faults(), 1);
        let Some(first) = ring.first_fault() else {
            panic!("misaligned vtable fault must be recorded");
        };
        assert_eq!(first.kind, FfiFaultKind::AbiMismatch as u8);
        assert_eq!(first.extra, align_of::<PnOsLeafVtableV1>() as u32);
    }

    #[allow(unsafe_code)]
    unsafe extern "C" fn ok_but_oversized_glyph(
        _ctx: *mut c_void,
        _cp: u32,
        _px_q4: u16,
        _scale_q8: u16,
        _dst_r8: *mut u8,
        _dst_cap: u32,
        out_wh4: *mut u16,
    ) -> u32 {
        if !out_wh4.is_null() {
            // SAFETY: `out_wh4` points to a 4-element `u16` buffer per `OsLeafBridgeV1`.
            unsafe {
                *out_wh4 = 64;
                *out_wh4.add(1) = 64;
            }
        }
        PN_HOST_OK
    }

    #[allow(unsafe_code)]
    unsafe extern "C" fn ok_but_nul_clipboard(
        _ctx: *mut c_void,
        dst_utf8: *mut u8,
        dst_cap: u32,
        out_len: *mut u32,
    ) -> u32 {
        if dst_utf8.is_null() || out_len.is_null() || dst_cap < 4 {
            return 1;
        }
        // SAFETY: `dst_utf8` holds >= 4 bytes and `out_len` holds one `u32`.
        unsafe {
            *dst_utf8 = b'a';
            *dst_utf8.add(1) = 0;
            *dst_utf8.add(2) = b'b';
            *out_len = 3;
        }
        PN_HOST_OK
    }

    #[test]
    fn repeated_post_call_glyph_and_clipboard_faults_trip_circuit_breakers() {
        let mut vt = PnOsLeafVtableV1::empty(ptr::null_mut());
        vt.rasterize_glyph = Some(ok_but_oversized_glyph);
        vt.read_clipboard_sanitized = Some(ok_but_nul_clipboard);
        let Ok((mut bridge, _)) = OsLeafBridgeV1::new(vt, 0) else {
            panic!("valid vtable must initialize bridge");
        };

        let mut glyph_buf = [0u8; 16];
        for t in [10u64, 20, 30] {
            assert_eq!(
                bridge.rasterize_glyph(u32::from(b'A'), 256, 256, &mut glyph_buf, t),
                Err(FfiFaultKind::BufferTooSmall)
            );
        }
        assert!(bridge.fault_ring().is_breaker_open(LEAF_GLYPH));
        assert_eq!(
            bridge.rasterize_glyph(u32::from(b'A'), 256, 256, &mut glyph_buf, 40),
            Err(FfiFaultKind::HostError)
        );

        let mut clip_buf = [0u8; 16];
        for t in [10u64, 20, 30] {
            assert_eq!(
                bridge.read_clipboard_sanitized(&mut clip_buf, t),
                Err(FfiFaultKind::InvalidUtf8)
            );
        }
        assert!(bridge.fault_ring().is_breaker_open(LEAF_CLIPBOARD));
        assert_eq!(
            bridge.read_clipboard_sanitized(&mut clip_buf, 40),
            Err(FfiFaultKind::HostError)
        );
    }

    #[test]
    fn pn_assure_04_ffi_boundary_caps_reject_oversized_ops_dims_and_r8_atlas_into_fault_ring() {
        let mut ring = FfiFaultRing::new();
        assert_eq!(
            validate_display_list_cap(MAX_FFI_DISPLAY_OPS, &mut ring, 1),
            Ok(())
        );
        assert_eq!(
            validate_display_list_cap(MAX_FFI_DISPLAY_OPS + 1, &mut ring, 2),
            Err(FfiBoundaryError::DisplayListTooLarge {
                ops: MAX_FFI_DISPLAY_OPS + 1,
                max: MAX_FFI_DISPLAY_OPS,
            })
        );
        assert_eq!(
            validate_surface_dims_rgba(1920, 1080, &mut ring, 3),
            Ok(1920 * 1080 * 4)
        );
        assert_eq!(
            validate_surface_dims_rgba(0, 1080, &mut ring, 4),
            Err(FfiBoundaryError::SurfaceDimInvalid {
                width_px: 0,
                height_px: 1080,
            })
        );
        assert_eq!(
            validate_surface_dims_rgba(MAX_FFI_SURFACE_DIM_PX + 1, 10, &mut ring, 5),
            Err(FfiBoundaryError::SurfaceDimInvalid {
                width_px: MAX_FFI_SURFACE_DIM_PX + 1,
                height_px: 10,
            })
        );
        assert!(ring.is_breaker_open(LEAF_PRESENT));

        assert_eq!(
            validate_glyph_atlas_upload_r8(256, 256, 65_536, &mut ring, 6),
            Ok(65_536)
        );
        assert_eq!(
            validate_glyph_atlas_upload_r8(8192, 4096, 0, &mut ring, 7),
            Err(FfiBoundaryError::GlyphAtlasTooLarge {
                bytes: 33_554_432,
                max: MAX_FFI_GLYPH_ATLAS_BYTES,
            })
        );
        assert_eq!(
            validate_glyph_atlas_upload_r8(64, 64, 128, &mut ring, 8),
            Err(FfiBoundaryError::GlyphAtlasLenMismatch {
                expected: 4096,
                actual: 128,
            })
        );
        assert_eq!(ring.format_telemetry_tail(16).len(), 5);
    }

    #[test]
    #[allow(unsafe_code)]
    fn m28_read_clipboard_sanitized_enforces_cap_and_pn_assure_03_filter() {
        use core::sync::atomic::{AtomicUsize, Ordering};

        static CALL_COUNT: AtomicUsize = AtomicUsize::new(0);
        static PAYLOAD_IDX: AtomicUsize = AtomicUsize::new(0);
        const BAD_PAYLOADS: [&[u8]; 4] = [
            b"\x1b[200~hi",
            "a\u{202E}b".as_bytes(),
            "a\u{0600}b".as_bytes(),
            "a\u{1BCA0}b".as_bytes(),
        ];

        unsafe extern "C" fn bad_clipboard(
            _ctx: *mut c_void,
            dst: *mut u8,
            cap: u32,
            out_len: *mut u32,
        ) -> u32 {
            CALL_COUNT.fetch_add(1, Ordering::SeqCst);
            let idx = PAYLOAD_IDX.load(Ordering::SeqCst) % BAD_PAYLOADS.len();
            let bytes = BAD_PAYLOADS[idx];
            if dst.is_null() || out_len.is_null() || (cap as usize) < bytes.len() {
                return 1;
            }
            // SAFETY: caller passes valid buffer of `cap` bytes and live `out_len`.
            unsafe {
                core::ptr::copy_nonoverlapping(bytes.as_ptr(), dst, bytes.len());
                *out_len = bytes.len() as u32;
            }
            PN_HOST_OK
        }

        unsafe extern "C" fn good_clipboard(
            _ctx: *mut c_void,
            dst: *mut u8,
            cap: u32,
            out_len: *mut u32,
        ) -> u32 {
            let bytes = "ok\n\t\u{FE0F}!".as_bytes();
            if dst.is_null() || out_len.is_null() || (cap as usize) < bytes.len() {
                return 1;
            }
            // SAFETY: caller passes valid buffer of `cap` bytes and live `out_len`.
            unsafe {
                core::ptr::copy_nonoverlapping(bytes.as_ptr(), dst, bytes.len());
                *out_len = bytes.len() as u32;
            }
            PN_HOST_OK
        }

        let mut good_vt = PnOsLeafVtableV1::empty(ptr::null_mut());
        good_vt.read_clipboard_sanitized = Some(good_clipboard);
        let Ok((mut good_bridge, _)) = OsLeafBridgeV1::new(good_vt, 0) else {
            panic!("valid vtable must construct bridge");
        };
        let mut ok_buf = [0u8; 64];
        assert_eq!(
            good_bridge.read_clipboard_sanitized(&mut ok_buf, 1),
            Ok("ok\n\t\u{FE0F}!".len())
        );

        CALL_COUNT.store(0, Ordering::SeqCst);
        let mut bad_vt = PnOsLeafVtableV1::empty(ptr::null_mut());
        bad_vt.read_clipboard_sanitized = Some(bad_clipboard);
        let Ok((mut bad_bridge, _)) = OsLeafBridgeV1::new(bad_vt, 0) else {
            panic!("valid vtable must construct bridge");
        };
        let mut huge = vec![0u8; MAX_HOST_CLIPBOARD_BYTES + 1];
        assert_eq!(
            bad_bridge.read_clipboard_sanitized(&mut huge, 2),
            Err(FfiFaultKind::BufferTooSmall)
        );
        assert_eq!(CALL_COUNT.load(Ordering::SeqCst), 0);

        // Fresh bridge so the 3-in-5s breaker trips strictly from the 3 PN-ASSURE-03 faults.
        let Ok((mut bad_filter_bridge, _)) = OsLeafBridgeV1::new(bad_vt, 0) else {
            panic!("valid vtable must construct bridge");
        };
        let mut buf = [0u8; 64];
        for (i, t) in [10u64, 20, 30].into_iter().enumerate() {
            PAYLOAD_IDX.store(i, Ordering::SeqCst);
            assert_eq!(
                bad_filter_bridge.read_clipboard_sanitized(&mut buf, t),
                Err(FfiFaultKind::InvalidUtf8)
            );
        }
        assert!(
            bad_filter_bridge
                .fault_ring()
                .is_breaker_open(LEAF_CLIPBOARD)
        );
    }
}
