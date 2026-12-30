# SBC KMS Run Mode Requires VT Control

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Security

* Make `srx-sbc-kms --run` stop with a nonzero exit and restore the signal mask when VT switch setup fails. Before this change, it continued with a warning, so typed keys also reached the console shell, for example from an SSH session.
* Add the `--allow-no-vt` flag for tests. It requires `--run`. The `sbc-kiosk` example uses the same rule.
* Document `SRX_VT_DEVICE=/dev/tty1` for `srx-sbc-kms` and `srx-sbc-supervise` started from SSH.
