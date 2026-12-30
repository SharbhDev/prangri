# Workbench Intent Apply Path

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Changed

* `PrangriWorkbench::step_frame` now applies queued `UiIntent` values for pane focus, workspace morph, and text input.
* The workbench applies the queue before each later call that reads or writes the same state.
* `PrangriWorkbench::pending_intent_count` replaces `intents`, so callers cannot push into the private queue.
