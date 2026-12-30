**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

- Added the `input_events` field to `pn.first-hour.v1` receipts. The field records up to `32` pointer clicks and printable ASCII keys with an `os` or `synthetic` source.
- Added `FirstHourInputEvent`, `FirstHourInputSource`, `MAX_RECEIPT_INPUT_EVENTS`, and `input_events_json` to `pn-desktop`.
- Added `PnWindow::input_events` and `PnWindow::record_input_failure` to `pn-kit`. A recorded failure writes the fail-closed class `input_unhandled`.

### Changed

- Changed `PnWindow::write_receipt` to serialize through `pn_desktop::FirstHourReceipt`.
