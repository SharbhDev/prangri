# pn-widgets

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9

`pn-widgets` provides the 108-entry `WIDGET_CATALOG` of retained controls and composites for [Prangri](https://prangri.dev), including `TextField`, `ButtonBar`, `CodeEditorWidget`, `UnifiedDiffWidget`, `CommandPaletteWidget`, `SafetyCapsuleCard`, `TileWallboardWidget`, and the clean-room shadcn kit map.

## Posture

* Zero third-party runtime dependencies.
* `#![forbid(unsafe_code)]` across the crate.
* Publish slot `8` of `10` in the Prangri release order.
* Application authors import `pn-kit` instead of this crate.

## Status

`pn-widgets` keeps `publish = false` while `VERSION` is `0.0.1`. See the [Prangri repository](https://github.com/Tantrh/prangri) for architecture and license terms (`Apache-2.0`).
