**Author:** Rishav Kumar
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Guard the `PrangriWorkbench::handle_key_chord` raw `KeyEvent::Char` branch so it returns early while an IME preedit is active. The `Editor` pane text, the a11y commit, and `BufferRev` stay frozen until commit or cancel, which matches the `TextField` composition guard.
