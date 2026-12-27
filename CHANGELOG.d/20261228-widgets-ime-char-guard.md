**Author:** Rishav Kumar
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Guard `TextField` raw `WidgetKey::Char` input with the new `TextEditPrimitive::insert_char`, which returns `SuppressedDuringComposition` while an IME preedit is active. The preedit and `buffer_rev` stay frozen until `ImeCommit` or `ImeCancel`.
