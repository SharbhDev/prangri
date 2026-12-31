**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

- Tightened soft CSI stripping in `pn-site` terminal sanitization so `-` and `:` after bare CSI introducers cannot swallow `sk-ant-`, `sk-proj-`, `SRX-SECRET:`, or PEM prefixes.
