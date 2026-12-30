# SHM Viewport Writer Window

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Made `ShmViewportWriter` compute the frame checksum before it opens the seqlock. The shorter write window lets readers accept more frames while the writer publishes.
