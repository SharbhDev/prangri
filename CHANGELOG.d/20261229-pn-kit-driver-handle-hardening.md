**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Re-validate `DesignSystem` tokens, metrics, and trust tier in `SoftwareSurfaceDriver::set_theme`, `WireSurfaceDriver::set_theme`, and `KitSurface::set_theme` before mutating active state or clearing the canvas.
* Compute `Tv10ft` `SurfaceKind::default_safe_insets_px` with `u64` ceiling division so `>= 5%` overscan holds on non-multiples of 20 without premature `u32` saturation.
* Use checked `usize::try_from` index conversions in `HandleTable::get`, `HandleTable::get_mut`, and `HandleTable::remove` (`#285`).
