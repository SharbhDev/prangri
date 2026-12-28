# Prangri `pn-kit` Export Facade and Six-Surface Host ABI

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Implemented
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-28
* **References:** [Design System & Substrate](./design-system-and-pn-kit.md) | [Component Architecture](./component-architecture.md) | [M3B Addendum](./component-m3b-addendum.md) | [Rust Host Exit](./rust-host-shulni-exit.md) | [Architecture](./architecture.md) | [C11 ABI Spec](../specs/abi.md) | [Brand Design](../brand/DESIGN.md) | [ADR-0004](../adr/0004-shulni-evolution.md) | [ADR-0005](../adr/0005-namespace-and-governance.md) | [ADR-0006](../adr/0006-os-leaf-ime-dpi-a11y.md) | [ADR-0008](../adr/0008-abi-parity-and-snapshot-replay.md) | [ADR-0010](../adr/0010-component-architecture.md) | [ADR-0011](../adr/0011-adaptive-fidelity-unification.md) | [ADR-0013](../adr/0013-desktop-host-and-staged-shulni.md) | [ADR-0014](../adr/0014-design-system-and-display-op-v2.md)

## Overview

This RFC defines the follow-on export facade and native host ABI for **Prangri (`pn`)**. It builds on Phase-0/S1 (`e-pn12`, commits `e38d572` and `0369def`) and live `main` (`52c6c88`).

This proposal specifies six concrete modules:

1. **`crates/pn-kit` Export Facade:** A zero-dependency `#![forbid(unsafe_code)]` crate that re-exports all 28 `WIDGET_CATALOG` entries, tokens, and `PnBackendDriver`.
2. **Six-Surface `OsSurfaceLeafV1` Host ABI:** A tracked `crates/pn-ffi/abi/pn_host.h` C11 contract (`PN_HOST_ABI_VERSION = 1u`) extending `e-pn11` `DesktopHost`.
3. **`FfiFaultRing` and Circuit Breakers:** A `2_048 B` (`Target`) allocation-free fault ring with sticky first-fault tracking and per-leaf fail-closed fallback.
4. **Shelf-Packed `R8` `GlyphAtlas`:** A bounded `<= 1 MiB` (`Target`) CPU atlas for `PN-DEF-006` native OS font rasterizers with pinned safety sigils.
5. **Binary `ThemePackV1` Envelope:** A `<= 4_096 B` (`Target`) `#[repr(C)]` `PNT1` pack compiled by `cargo xtask theme compile` and admitted as `Untrusted`.
6. **Fixed-Point APCA-W3 and OKLab LUTs:** `Q16.16` integer tables (`<= 4 KiB`, `Target`) for Wave 3 `wave3/pn_core/src/theme.sn` graduation.

Sharbh Track A (`v0.1.0`–`v0.4.0` on `gpui 0.3.x`) stays unblocked. The ten main workspace crates stay zero-dependency and `#![forbid(unsafe_code)]`.

### Baseline Already Landed on `main` (`52c6c88`)

* **`e-pn09` (`ADR-0010` + M3B Batches 1–2):** `PaintContext`, `WidgetEvent`, `AriaMirrorSnapshot`, and 28 `WIDGET_CATALOG` entries across `primitives/`, `controls/`, and `composites/`.
* **`e-pn10` (`ADR-0011`):** Allocation-free `pn_core::morph` adaptive fidelity kernel, `THEME_SCRIM_MIN_BPS`, and live gates `G17`/`G18`.
* **`e-pn11` (`ADR-0013`):** Opt-in `pn-ffi --features desktop-host` spike with `DesktopHost`, `ShapedRunCache` (`parley` + `swash`), `a11y_bridge`, and `SRX_GUI_BACKEND`.
* **`e-pn12` (`ADR-0014`):** `pn_core::{theme,glyph}`, `DisplayOp` v2 border and radius fields, `pn_render::{sdf,rom_glyph}`, extended `G13` (`states=48`, `builtin_ok=true`), `SurfacePreset::{Sbc, Desktop, Web}`, `DisplayListWireV1` (`PNW1`), and `/play/studio/` multi-surface playback.

### Architecture Flow

Arrows below show **runtime call and data flow** from Sharbh Track B through `pn-kit` to all six surfaces.

```mermaid
flowchart LR
    Host["Sharbh Track B Host"]
    Kit["crates/pn-kit (safe)"]
    SPI["PnBackendDriver SPI"]
    Core["pn-core / pn-widgets"]
    Atlas["R8 GlyphAtlas (1 MiB)"]
    FFI["pn-ffi OsSurfaceLeafV1"]
    Ring["FfiFaultRing (2 KiB)"]
    Surf["6 Surfaces + Rom8x16"]

    Host --> Kit
    Kit --> Core
    Kit --> SPI
    SPI --> Atlas
    SPI --> FFI
    FFI --> Ring
    FFI --> Surf
    Ring -->|"trip"| Surf
```

---

## 1. `crates/pn-kit` Export Facade

Place `crates/pn-kit` as a standalone crate in `Cargo.toml`'s `exclude` list initially. That keeps the ten-crate root workspace SBOM unchanged until `ADR-0015` promotes it for Sharbh Track B.

* **Crate posture:** `#![forbid(unsafe_code)]`, `#![deny(clippy::unwrap_used)]`, `#![deny(clippy::expect_used)]`, zero external Cargo dependencies.
* **Internal deps:** `pn-core`, `pn-layout`, `pn-render` (`default-features = false`), `pn-sbc`, `pn-seam`, `pn-web` (`default-features = false`), and `pn-widgets`.
* **Re-exports:** All 28 `WIDGET_CATALOG` items (`primitives/`, `controls/`, `composites/`), `DesignSystem`, `ThemeTokens`, `DesignMetrics`, `PRANGRI_DARK`, `PRANGRI_LIGHT`, `PRANGRI_METRICS`, `FidelityProfile`, `SurfaceProfile`, `GlyphProvider`, `encode_wire_v1`, and `validate_wire_v1`.

### Generational Handle Tables

All host-facing handles use an `8 B` copyable POD token so dangling or forged IDs fail closed without raw pointers:

```rust
pub const MAX_KIT_SURFACES: usize = 16;
pub const MAX_KIT_WIDGETS: usize = 4_096;
pub const MAX_KIT_THEMES: usize = 32;
pub const MAX_KIT_TIMERS: usize = 64;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct KitHandle<T> {
    pub index: u32,
    pub generation: u32,
    _marker: core::marker::PhantomData<fn() -> T>,
}

pub enum KitError {
    CapacityExceeded { max: usize },
    StaleHandle,
    InvalidSurface,
    ThemeRejected(pn_core::theme::ThemeValidationError),
    DriverUnavailable,
}
```

`HandleTable<T, CAP>` stores parallel `Option<T>` slots and `u32` generation counters. Freeing a slot wraps its generation with `wrapping_add(1)`, skipping `0` so zeroed handles stay invalid.

### `PnBackendDriver` SPI Trait

```rust
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SurfaceKind {
    Desktop = 0,
    Web = 1,
    Mobile = 2,
    Tablet = 3,
    Tv10ft = 4,
    Sbc512MiB = 5,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SurfaceCapabilities {
    pub kind: SurfaceKind,
    pub max_width_px: u32,
    pub max_height_px: u32,
    pub scale_q8: u16,
    pub refresh_hz_q8: u16,
    pub supports_sdf_aa: bool,
    pub supports_native_fonts: bool,
    pub supports_shadows: bool,
    pub safe_insets_px: [u16; 4], // top, right, bottom, left
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DriverFrameOutput {
    pub ops_executed: usize,
    pub next_deadline_us: Option<u64>, // None == 0 Hz dormant idle
    pub fallback_engaged: bool,
}

pub trait PnBackendDriver: core::fmt::Debug {
    fn capabilities(&self) -> SurfaceCapabilities;
    fn present(
        &mut self,
        list: &pn_core::SrxDisplayList,
        damage: &[pn_core::Rect],
        glyph_text: &str,
    ) -> Result<DriverFrameOutput, KitError>;
    fn set_theme(&mut self, ds: &pn_core::theme::DesignSystem) -> Result<(), KitError>;
}
```

### Six-Surface Degradation Matrix

| Widget Layer | Desktop | Web Canvas | Web ARIA | Mobile / Tablet | TV 10-ft | `512 MiB` SBC |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **`primitives/*`** (`5`) | `Full` | `Full` | `Mirror` | `DEG-MOB-SHEET` | `DEG-TV-DPAD` | `DEG-SBC-QUANT` |
| **`controls/*`** (`7`) | `Full` | `Full` | `Mirror` / `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `DEG-TV-DPAD` / `ReadOnly` | `DEG-SBC-QUANT` |
| **`composites/*`** (`16`) | `Full` | `Full` | `Mirror` / `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `DEG-TV-DPAD` / `ReadOnly` | `DEG-SBC-QUANT` |

Every surface preserves Band 2 `SafetyCapsuleCard` visibility, `focus_ring` contrast floors, and `0 Hz` dormant idle (`next_deadline_us == None`, `Target`).

---

## 2. Six-Surface `OsSurfaceLeafV1` C11 Host ABI

Keep all existing Wave 2 and Wave 3 `SRX_ABI_VERSION = 1u` headers frozen. Introduce a separate tracked header `crates/pn-ffi/abi/pn_host.h` defining `#define PN_HOST_ABI_VERSION 1u`.

Verify `pn_host.h` byte-for-byte with `diff -u`, C11 `_Static_assert` checks for every struct size and field offset, and matching Rust `core::mem::size_of` and `offset_of!` assertions inside `crates/pn-ffi/src/host_abi.rs`.

### `#[repr(C)]` POD Layouts

```c
#define PN_HOST_ABI_VERSION 1u

typedef enum pn_SurfaceKind_e {
    PN_SURFACE_DESKTOP     = 0u,
    PN_SURFACE_WEB         = 1u,
    PN_SURFACE_MOBILE      = 2u,
    PN_SURFACE_TABLET      = 3u,
    PN_SURFACE_TV_10FT     = 4u,
    PN_SURFACE_SBC_512MIB  = 5u
} pn_SurfaceKind_t;

typedef struct pn_SurfaceDescriptorV1_s {
    uint8_t  kind;
    uint8_t  flags;
    uint16_t scale_q8;
    uint32_t width_px;
    uint32_t height_px;
    uint16_t refresh_hz_q8;
    uint16_t reserved;
    uint16_t inset_top_px;
    uint16_t inset_right_px;
    uint16_t inset_bottom_px;
    uint16_t inset_left_px;
    uint64_t surface_epoch;
} pn_SurfaceDescriptorV1_t; // 32 bytes

_Static_assert(sizeof(pn_SurfaceDescriptorV1_t) == 32u, "desc size");
```

### `PnOsLeafVtableV1` Callback Contract

```c
typedef struct pn_OsLeafVtableV1_s {
    uint32_t struct_size;
    uint32_t abi_version; // must equal PN_HOST_ABI_VERSION (1u)
    void*    user_ctx;
    uint32_t (*present_rgba)(void* ctx, const uint8_t* rgba, uint32_t len, uint32_t stride);
    uint32_t (*request_wake)(void* ctx, uint64_t deadline_us);
    uint32_t (*query_ime_rect)(void* ctx, int32_t* out_xywh4);
    uint32_t (*push_a11y_update)(void* ctx, const uint8_t* utf8_json, uint32_t len);
    uint32_t (*rasterize_glyph)(void* ctx, uint32_t codepoint, uint16_t px_q4,
                                uint16_t scale_q8, uint8_t* dst_r8, uint32_t dst_cap,
                                uint16_t* out_wh4);
    uint32_t (*read_clipboard_sanitized)(void* ctx, uint8_t* dst_utf8, uint32_t dst_cap,
                                         uint32_t* out_len);
} pn_OsLeafVtableV1_t;
```

* **Validation:** Reject null vtables, `abi_version != 1u`, or `struct_size < sizeof(pn_OsLeafVtableV1_t)` fail-closed before calling any function pointer.
* **Panic boundary:** Wrap every Rust-side callback invocation in `std::panic::catch_unwind`. Panics return `SRX_FFI_PANIC_STATUS` (`u32::MAX`) and record into `FfiFaultRing`.
* **Pointer lifetime:** Borrowed pixel, text, and glyph slices stay valid strictly for the duration of the synchronous call. Hosts must copy bytes if retained.

### Native Font Providers (`PN-DEF-006`)

Gate OS font libraries behind opt-in `crates/pn-ffi --features native-fonts` so default `pn-ffi` and all ten root crates keep zero OS linkage:

* **macOS:** `CoreText` + `CoreGraphics` rasterizing monochrome `R8` coverage into caller `dst_r8`.
* **Linux:** `Fontconfig` + `FreeType` (`zero zbus` linkage verified via `cargo tree -e normal -i zbus`).
* **Windows:** `DirectWrite` grayscale bitmap rendering.

Each provider implements `pn_core::glyph::GlyphProvider`. Any load error, missing glyph, or circuit-breaker trip falls back fail-closed to `pn_render::rom_glyph::Rom8x16Provider`.

### Mobile, Tablet, and TV Native Adapters

Extend `DesktopHost` (`ADR-0013`) and `os_leaf.rs` (`ADR-0006`) without duplicating layout or safety logic:

* **iOS / iPadOS (`Mobile` / `Tablet`):** `UIKit` + `Metal` present surface, safe-area insets in `inset_*_px`, and `UITextInput` IME rectangle sync.
* **Android (`Mobile` / `Tablet`):** `SurfaceView` + minimal JNI leaf, `WindowInsets` mapping, and `InputConnection` UTF-16 guard.
* **tvOS / Android TV (`Tv10ft`):** D-pad focus routing through `pn_core::tv` Tarjan SCC reachability (`VER-SURF-50`), `5%` overscan safe insets, and `ReadOnly` text-field posture.

---

## 3. `FfiFaultRing` and Per-Leaf Circuit Breakers

Create `crates/pn-ffi/src/fault_ring.rs` with zero heap allocation and strict `K-INV-12` hygiene (numeric IDs only, zero raw user strings or paths).

```rust
pub const MAX_FFI_FAULT_SLOTS: usize = 64;
pub const MAX_FFI_LEAVES: usize = 8;
pub const BREAKER_TRIP_COUNT: u32 = 3;
pub const BREAKER_WINDOW_MS: u64 = 5_000;

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FfiFaultKind {
    None = 0,
    NullPointer = 1,
    AbiMismatch = 2,
    BufferTooSmall = 3,
    CallbackPanic = 4,
    HostError = 5,
    InvalidUtf8 = 6,
    Timeout = 7,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FfiFaultEntry {
    pub timestamp_ms: u64,
    pub seq: u64,
    pub leaf_id: u32,
    pub status_code: u32,
    pub extra: u32,
    pub kind: u8,
    pub tripped: u8,
    pub reserved: u16,
} // 32 bytes (64 * 32 = 2_048 B ring, Target)
```

* **Sticky first-fault slot:** Store the first fault since reset in `first_fault: Option<FfiFaultEntry>` so root cause survives subsequent cascading faults.
* **Saturating counter:** Track `total_faults: u64` with `saturating_add(1)`.
* **Per-leaf circuit breakers:** Maintain an `8`-entry table of `{ window_start_ms, count, state }`. Three consecutive faults inside `5_000 ms` latch the leaf breaker `Open`.
* **Fail-closed fallback:** An open font breaker routes to `Rom8x16Provider`. An open present breaker routes to headless CPU `SoftwareCompositor`. Only explicit host reset closes an open breaker.

---

## 4. Shelf-Packed Multi-Page `R8` `GlyphAtlas`

Add `crates/pn-render/src/glyph_atlas.rs` to back `PN-DEF-006` native OS font providers without GPU dependencies.

* **Hard bounds (`Target`):** `GLYPH_ATLAS_PAGE_DIM = 512` (`262_144 B` / page), `MAX_GLYPH_ATLAS_PAGES = 4`, total desktop ceiling `<= 1_048_576 B` (`1 MiB`).
* **Zero-cost SBC default:** When `Rom8x16Provider` is active or `desktop-vector-tiles` is disabled, allocate `0` pages (`0 B`, `Target`).
* **Pinned safety page (`Page 0`):** Pre-reserve printable ASCII (`0x20..=0x7E`) and Band 2 Safety Capsule sigils (`[LOW]`, `[MED]`, `[HIGH]`, `[BLKD]`) on page `0`. Never evict page `0`.
* **Deterministic LRU eviction (`Pages 1..=3`):** Allocate rows using monotonic shelf packing (`row_y`, `cursor_x`, `shelf_h`). When pages `1..=3` fill, reset and evict the single least-recently-used non-pinned page using monotonic frame epoch counters.
* **Preserved paths:** Keep `SoftwareCompositor`'s `16_384 B` (`Target`) reusable glyph scratch buffer and `RgbaAtlas` (`DisplayOp::AtlasQuad`) untouched.

---

## 5. Binary `ThemePackV1` Envelope and `cargo xtask theme`

Support external Sharbh Track B themes without linking a TOML parser into runtime crates.

```rust
pub const THEME_PACK_MAGIC: [u8; 4] = *b"PNT1";
pub const THEME_PACK_VERSION: u16 = 1;
pub const MAX_THEME_PACK_BYTES: usize = 4_096; // Target

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThemePackHeaderV1 {
    pub magic: [u8; 4],   // "PNT1"
    pub version: u16,     // 1
    pub flags: u16,       // reserved 0
    pub payload_len: u32, // exact POD byte count
    pub fnv1a64: u64,     // FNV-1a over payload bytes
} // 20 bytes (unpadded packed LE serialization)
```

* **Serialization:** Encode little-endian fixed-order fields for `ThemeTokens` and `DesignMetrics` into `crates/pn-core/src/theme_pack.rs` (`encode_theme_pack_v1`, `decode_theme_pack_v1`).
* **Untrusted admission:** `decode_theme_pack_v1` checks magic, version, length (`<= 4_096 B`), `FNV-1a` checksum, and then calls `DesignSystem::try_from_tokens(tokens, metrics, ThemeTrustTier::Untrusted)`. Anti-spoofing floors (`focus_ring`, `focus_ring_outer`, `border_focus_px >= 2`, `reduced_motion`, `cvd_safe`) and contrast/Machado floors run unconditionally.
* **Offline compiler:** Add `crates/pn-xtask/src/theme.rs` providing:
  * `cargo xtask theme compile --in <brand.toml> --out <pack.pnt1>`
  * `cargo xtask theme verify <pack.pnt1>`
  Reuse the strict flat TOML subset parser already proven in `crates/pn-site/src/core/theme_toml.rs`.

---

## 6. Fixed-Point Integer LUT APCA-W3 and OKLab Checks

Enable Wave 3 Shulni graduation (`wave3/pn_core/src/theme.sn`) with zero libm `f64::powf` or `cbrt` drift across platforms.

* **Module:** `crates/pn-core/src/theme_lut.rs` (`#![forbid(unsafe_code)]`, zero external deps).
* **Tables (`<= 4 KiB` static ROM, `Target`):**
  * `SRGB_TO_LIN_Q24: [u32; 256]` (`1_024 B`) — exact `IEC 61966-2-1` linearization in `Q8.24`.
  * `APCA_EXP_LUT_Q16: [u32; 257]` (`1_028 B`) — piecewise linear/cubic table for `0.55..=0.65` luminance exponents.
  * `CBRT_LUT_Q16: [u32; 257]` (`1_028 B`) — piecewise table for linear-RGB to OKLab cube root.
* **Accuracy contract (`Target`):** Oracle tests compare every `PRANGRI_DARK` and `PRANGRI_LIGHT` pair against `pn_core::theme` `f64` math:
  * APCA-W3 absolute error `<= 0.05 Lc`.
  * Machado (2009) `s = 1.0` OKLab `ΔE_OK` error `<= 0.0005`.
* **Wave 3 readiness:** Keep all arithmetic in checked/widened `u64`/`i64` integer ops so `wave3/pn_core/src/theme.sn` clears `sn-verify --strict-no-trap` (`0` unknown, `0` refuted).

---

## 7. Alternatives Considered

| Alternative | Trade-Off | Decision |
| :--- | :--- | :--- |
| Add `crates/pn-kit` to root `workspace.members` now | Expands the ten-crate root workspace before Track B exists. | Exclude initially; promote via `ADR-0015` when Track B integrates. |
| Reuse `SRX_ABI_VERSION = 1u` headers for OS leaf vtables | Risks breaking frozen Wave 2/3 C11 struct layouts. | Isolate host vtables in `crates/pn-ffi/abi/pn_host.h` (`PN_HOST_ABI_VERSION = 1u`). |
| Embed a runtime TOML parser in `pn-core` | Adds parser surface and heap churn to runtime crates. | Compile offline via `cargo xtask theme compile` into `ThemePackV1`. |
| Evict `Page 0` in `GlyphAtlas` under pressure | Could drop Band 2 safety sigil glyphs during fault storms. | Pin ASCII + Band 2 sigils permanently on `Page 0`. |
| Keep `f64::powf` in Wave 3 `.sn` | Violates deterministic integer-only `.sn` verification goals. | Add `Q16.16` integer LUTs checked against the `f64` oracle. |

---

## 8. Risks and Mitigations

| Risk | Impact | Mitigation |
| :--- | :--- | :--- |
| Host vtable pointer mismatch or panic | Crash or UB across C11 callback boundary. | Check `struct_size` and `abi_version == 1u`, wrap callbacks in `catch_unwind`, log to `FfiFaultRing`. |
| Native font dependency bloat (`zbus` leak) | Violates `pn-ffi` minimal-dependency policy. | Gate behind `--features native-fonts` and assert zero `zbus` in Linux CI. |
| Unbounded atlas growth on large CJK docs | Exceeds desktop memory ceiling. | Hard-cap at `4` pages (`<= 1 MiB`, `Target`) with whole-page LRU eviction on `Pages 1..=3`. |
| Spoofed external `ThemePackV1` | Masks focus rings or safety risk indicators. | Always admit packs with `ThemeTrustTier::Untrusted` and enforce `FNV-1a` + anti-spoofing floors. |
| `Q16.16` LUT rounding drift | False pass/fail on borderline contrast colors. | Gate against `pn_core::theme` `f64` oracle within `0.05 Lc` and `0.0005 ΔE_OK` (`Target`). |

---

## 9. Non-Functional Requirements

* **Security:** `KitHandle<T>` prevents forged references. `FfiFaultRing` stores numeric codes only (`K-INV-12`). `ThemePackV1` admits external packs strictly as `Untrusted`.
* **Memory budgets (`Target`):**
  * `FfiFaultRing`: `2_048 B` fixed (`64 * 32 B`).
  * `GlyphAtlas`: `0 B` on SBC / ROM path; `<= 1_048_576 B` (`1 MiB`) desktop cap.
  * `ThemePackV1`: `<= 4_096 B` per pack.
  * `theme_lut` static ROM: `<= 4_096 B`.
* **Dormancy:** `DriverFrameOutput::next_deadline_us == None` enforces `0 Hz` idle (`Target`) across all six surfaces.
* **Rollout:** Implement behind opt-in features (`native-fonts`, `desktop-host`) with one-restart fallback to `Rom8x16Provider` and CPU `SoftwareCompositor`.

---

## 10. Two-Stage Implementation Plan

### Stage A: Pure-Rust `pn-kit`, `GlyphAtlas`, `ThemePackV1`, and Fixed-Point LUTs

* `adr/0015-pn-kit-and-host-abi.md` (**Create**): Record `crates/pn-kit` facade, `PN_HOST_ABI_VERSION = 1u`, and `ThemePackV1` governance.
* `crates/pn-kit/{Cargo.toml,src/lib.rs,src/handles.rs,src/driver.rs}` (**Create**, excluded from root workspace initially): Export 28 widgets, `DesignSystem`, `KitHandle<T>`, `HandleTable`, and `PnBackendDriver`.
* `crates/pn-render/src/glyph_atlas.rs` (**Create**) & `crates/pn-render/src/lib.rs` (**Modify**): Shelf-packed `4`-page `512x512` `R8` atlas with pinned `Page 0` and LRU `Pages 1..=3`.
* `crates/pn-core/src/theme_pack.rs` (**Create**) & `crates/pn-core/src/theme_lut.rs` (**Create**) & `crates/pn-core/src/lib.rs` (**Modify**): `PNT1` binary encoder/decoder (`Untrusted` admission) and `Q16.16` APCA/OKLab LUTs.
* `crates/pn-xtask/src/theme.rs` (**Create**) & `crates/pn-xtask/src/main.rs` (**Modify**): `cargo xtask theme compile|verify`.
* `plan/` (**Modify**): Add epic `e-pn13-pn-kit-host-abi` and Stage A task record.

### Stage B: Six-Surface `OsSurfaceLeafV1` ABI, `FfiFaultRing`, and Native Font/Surface Leaves

* `crates/pn-ffi/abi/pn_host.h` (**Create**): Tracked C11 header (`PN_HOST_ABI_VERSION = 1u`) with `_Static_assert` checks.
* `crates/pn-ffi/src/fault_ring.rs` (**Create**): `2_048 B` (`Target`) `FfiFaultRing` with sticky `first_fault` and `8` circuit breakers.
* `crates/pn-ffi/src/host_abi.rs` (**Create**) & `crates/pn-ffi/src/lib.rs` (**Modify**): `#[repr(C)]` mirrors, `size_of`/`offset_of!` assertions, and `catch_unwind` callback shims.
* `crates/pn-ffi/src/fonts/` (**Create**, behind `--features native-fonts`): `CoreText`, `Fontconfig`/`FreeType`, and `DirectWrite` `GlyphProvider` adapters.
* `crates/pn-ffi/src/surfaces/` (**Create**, feature-gated): Mobile, tablet, and TV `OsSurfaceLeafV1` adapters extending `DesktopHost`.
* `plan/` & `CHANGELOG.d/` (**Modify**): Complete `e-pn13` task records and changelog fragment.

### Verification Plan

* **Stage A required unit tests:**
  * `pn_kit`: `stale_handle_rejected_after_remove_and_wrap`, `handle_table_enforces_hard_caps`, `kit_exports_all_28_catalog_entries`.
  * `pn_render::glyph_atlas`: `page0_safety_sigils_never_evict`, `lru_evicts_oldest_unpinned_page`, `atlas_stays_within_1_mib_cap`.
  * `pn_core::theme_pack`: `theme_pack_roundtrips_builtin_themes`, `theme_pack_rejects_bad_checksum_and_spoofed_focus`.
  * `pn_core::theme_lut`: `lut_apca_within_0_05_lc_of_oracle`, `lut_machado_oklab_within_0_0005_of_oracle`.
* **Stage B required unit tests:**
  * `pn_ffi::fault_ring`: `first_fault_sticky_across_overflow`, `breaker_trips_at_3_faults_in_5s_and_falls_back`.
  * `pn_ffi::host_abi`: `host_abi_size_and_offset_match_c11_header`, `panicking_callback_returns_sentinel_and_logs_fault`, `rejects_mismatched_abi_version_or_struct_size`.
* **Commands:**
  * `cargo test --manifest-path crates/pn-kit/Cargo.toml`
  * `cargo test --workspace`
  * `cargo test --manifest-path crates/pn-ffi/Cargo.toml`
  * `cargo test --manifest-path crates/pn-ffi/Cargo.toml --features desktop-host`
  * `cargo xtask docs check && cargo xtask plan check && cargo xtask agents check && cargo xtask gates check && cargo xtask changelog check && cargo xtask site check && cargo xtask sbom --check`
