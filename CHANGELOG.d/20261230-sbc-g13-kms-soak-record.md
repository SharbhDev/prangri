# SBC G13 KMS Soak Record

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Count `DRM_EVENT_FLIP_COMPLETE` events and missed vblanks in `KmsDisplay`. The display reads the CRTC vblank counter before each page flip and compares it with the flip event sequence.
* Add `KmsDisplay::program_palette` and `KmsDisplay::read_gamma_lut`, which read the CRTC `GAMMA_LUT` blob back from the kernel.
* Add `sbc_evidence::post_lut_audit`, which checks `24` themes x `2` `cvd_safe` states on the scanout colors after the LUT.
* Add flip, missed-vblank, and post-LUT fields to the `pn-sbc-g13-soak` report. Without KMS, these fields stay `0` and `false`.
* Add `pn-sbc-g13-soak --require-kms --evidence-commit SHA`. It prints one `G13-HW-KMS-SOAK` `pn-measured-evidence/1` record and writes no file.
* The `C8` check on the vc4 driver of a physical Pi stays open in issue `#316`. All `G13` values stay `Target` until that run.
