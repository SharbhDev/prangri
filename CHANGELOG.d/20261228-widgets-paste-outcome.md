**Author:** Rishav Kumar
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Return `TextEditOutcome::Stripped { stripped_chars }` when sanitization removes every input char, so `TextField` emits `WidgetAction::None` instead of a spurious `TextChanged`.
