<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-14b"
key = "t-pn14-pn-desktop-leaf"
kind = "task"
title = "Split published pn-desktop leaf from pn-ffi"
status = "done"
priority = "p0"
epic = "e-pn14-desktop-preview"
depends_on = ["t-pn14-governance-canon", "t-pn11-three-os-ci"]

[ext]
milestone = "v0.1.0-alpha"
```

# Task: Split Published `pn-desktop` Leaf from `pn-ffi`

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Done
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Create `pn-desktop` as the desktop window leaf. Move `DesktopHost` ownership there.
* Keep `pn-ffi` unpublished. Keep `pn-kit` free of `unsafe`.
* Hit-test pointer clicks, focus the widget, and send `PointerDown`.
