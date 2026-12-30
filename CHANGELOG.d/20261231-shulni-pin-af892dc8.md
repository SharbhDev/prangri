# Upgrade `SHULNI_SHA` to `af892dc8`

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Changed

* Pin `.srx/shulni.lock` to Shulni `af892dc84c177abcccb4609d10a56aca54d45f47` (`OBL_OVERFLOW` strict overflow proofs, pure-`.sn` `sn-verify` stdio JSON worker, and selfhost trapping arithmetic helpers).
* Update `.srx/gates.yaml` and `specs/abi.md` to reference `SHULNI_SHA=af892dc84c177abcccb4609d10a56aca54d45f47`; Wave 2 (`169/169` functions, `60/60` obligations), Wave 3 (`452/452` functions, `852/852` obligations), and 20-target `wasm32` totals (`156,218 B` raw, `62,972 B` gzip) are unchanged.
