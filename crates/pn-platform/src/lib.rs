//! Pure-Rust Prangri platform leaf: clipboard quarantine (`INV-GUI-02`), SHM seqlock,
//! `UiStateStore` (`VER-SURF-29`), CUJ 2 GPU recovery, `KeybindingResolver`, and `GlyphRasterizer`.

#![forbid(unsafe_code)]

pub mod clipboard;
pub mod keymap;
pub mod recovery;
pub mod shm;
pub mod state;

pub use clipboard::{
    ClipboardPayload, MAX_CLIPBOARD_IMAGE_BYTES, MAX_CLIPBOARD_TEXT_BYTES, QuarantineError,
    SanitizedClipboard, quarantine_clipboard,
};
pub use keymap::{
    Builtin8x16Rasterizer, GlyphKey, GlyphRasterizer, KeyAction, KeyChord, KeyContext,
    KeybindingResolver, RasterizedGlyph,
};
pub use recovery::{
    GPU_RESET_LIMIT, GPU_RESET_WINDOW_MS, GpuRecoveryController, HostCapabilities, RecoveryOutcome,
};
pub use shm::{
    MAX_SEQLOCK_RETRIES, MAX_VIEWPORT_PAYLOAD_BYTES, PACKED_VIEWPORT_MAGIC,
    PACKED_VIEWPORT_VERSION, PackedViewportFrameV1, PackedViewportReader, ShmError,
    viewport_fnv1a64,
};
pub use state::{
    JsonParser, StateDecodeError, UI_STATE_SCHEMA_VERSION, UiStateRecord, UiStateStore,
    decode_ui_state_json, encode_ui_state_json,
};
