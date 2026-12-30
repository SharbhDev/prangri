# SBC Measured Evidence Record Emitter

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add `pn_ffi::sbc_evidence`. It builds `pn-measured-evidence/1` records with the field names of `specs/evidence.md`.
* Add `/proc/<pid>/status`, `/proc/<pid>/stat`, `/proc/meminfo`, `/etc/os-release`, and device-tree model parsers, a UTC formatter, and the `G14` and `G13` verdicts.
* Give the `Measured` tag only to a Raspberry Pi Zero 2 W host. Other hosts get `Target`, which the validator rejects.
* Add the `sbc_evidence_contract` test. It runs on every host OS. The module never writes into `.srx/evidence/`.
