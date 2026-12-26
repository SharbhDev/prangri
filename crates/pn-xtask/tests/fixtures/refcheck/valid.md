---
diataxis: howto
scope: shipped_001
paths:
  - "Cargo.toml"
symbols:
  - "pn-shell"
diagnostics:
  - "G14-sbc-workloads"
---
# Valid Fixture

```sh verify=cmd
cargo run --bin srx-gui -- gates --json
```

```sh verify=external
git status
```

```sh verify=output
OK
```

Reference `SRX_CORE_BACKEND` safely.
