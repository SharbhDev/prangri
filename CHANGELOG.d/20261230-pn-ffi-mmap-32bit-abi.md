# 32-Bit `mmap` ABI in `pn-ffi`

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Fixed a wrong `mmap` offset on 32-bit glibc Linux in the `shm-reader` and `sbc-kms` leaves. `pn-ffi` now links `mmap64`.
