**Author:** Rishav Kumar
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Walk the `MorphPolicyEngine` automatic ladder with `FidelityProfile::step_down` and `step_up` across `F0`–`F5`. Fire `FRAME_BUDGET` backoff and the session latch only on a real demotion.
