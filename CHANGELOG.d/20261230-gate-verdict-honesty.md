# Gate Verdict Honesty in `pn-shell`

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Set `GateSuiteReport.tier0_pass` from the gate results. A failed gate now clears `tier0_pass`, as `wave3/pn_shell/src/gates.sn` does.
* Made `INV-GUI-02-clipboard` require that HTML quarantine removes the `<script>` body. A non-empty result alone no longer passes.
* Changed the `VER-SURF-67-web-csp-isolation` detail and `.srx/gates.yaml` threshold to name only the error codes that the gate asserts (`E01`, `E02`, `E03`, `E05`). `E04` has no toolkit producer.
