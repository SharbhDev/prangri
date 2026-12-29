# SBC CPU Threshold Reconciliation

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add the canonical `G14` budget table and the stop-loss archive procedure to `ADR-0002`.

### Fixed

* Use one Target and one Hard Fail value per `G14` metric in the roadmap, `.srx/gates.yaml`, `DEFERRED.md`, `design/sbc.md`, the plan DAG, the website budget table, and `pn-sbc` doc comments. Dormant CPU Target is `<= 0.5%` and Hard Fail is `> 5.0%`. Flood CPU at `30 Hz` Target is `<= 5.0%`.
* Make `pn-sbc-g14-bench` compare dormant CPU with `TARGET_SBC_DORMANT_CPU_MILLIPCT` (`<= 0.5%`) instead of a literal `< 500`.
