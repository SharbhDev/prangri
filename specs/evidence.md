# Normative Specification: Measured Evidence Records

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Normative
* **Standard:** ASD-STE100 Issue 9
* **References:** [Gates Ledger](../.srx/gates.yaml) | [Deferred Register](../DEFERRED.md) | [SBC Spec](./sbc.md)

This document defines the record that turns a device run into `Measured` evidence for a hardware gate.
`cargo xtask gates check` validates each record.

## 1. Scope

| Gate | Record path | Deferred row |
| :--- | :--- | :--- |
| `G14-HW-PI-ZERO` | `.srx/evidence/G14-HW-PI-ZERO.json` | `PN-DEF-001` |
| `G13-HW-KMS-SOAK` | `.srx/evidence/G13-HW-KMS-SOAK.json` | `PN-DEF-002` |

The repository holds no record until a device run occurs.
Each gate stays in `roadmap_gates` until that time.

The [`ci-kms` workflow](../.github/workflows/ci-kms.yml) tests the kiosk on the virtual `vkms` device.
It is not a device run. It creates no record, and no value from it is `Measured`.

## 2. Record Format (`pn-measured-evidence/1`)

A record is one JSON object of `64 KiB` or less.
This template is not a valid record. The validator rejects each `<...>` value.

```json
{
  "schema": "pn-measured-evidence/1",
  "gate_id": "<G14-HW-PI-ZERO or G13-HW-KMS-SOAK>",
  "tag": "Measured",
  "captured_utc": "<YYYY-MM-DDTHH:MM:SSZ>",
  "hardware": { "model": "<device-tree model>", "mem_total_bytes": 0 },
  "os": { "name": "<PRETTY_NAME from /etc/os-release>", "kernel": "<uname -r>" },
  "commit": "<40-digit commit id of the measured build>",
  "command": "<exact command line>",
  "results": {}
}
```

| Field | Rule |
| :--- | :--- |
| `schema` | Equals `pn-measured-evidence/1`. |
| `gate_id` | Equals the file name without `.json`. |
| `tag` | Equals `Measured`. |
| `captured_utc` | A real UTC time. Not in the future. Not older than the commit. One day of clock error is permitted. |
| `hardware.model` | Starts with `Raspberry Pi Zero 2 W`. |
| `hardware.mem_total_bytes` | `MemTotal` in bytes: `256 MiB` to `512 MiB`, a multiple of `1024`. |
| `os.name` | Not empty. |
| `os.kernel` | A Linux release such as `MAJOR.MINOR.PATCH`, major `4` or later. |
| `commit` | A lowercase id that is an ancestor of `HEAD`. |
| `command` | `G14`: runs `srx-sbc-kms`. `G13`: runs `srx-sbc-kms`, or `pn-sbc-g13-soak` with `--require-kms`. No `--probe` or `--help`. |
| `results` | The gate fields in Sections 3 and 4. |

A host without a device tree reports the model as `DMI: <vendor> <product>`.
Its record has the tag `Target`, and the validator rejects it.

The top level, `hardware`, and `os` accept no other fields.
`results` accepts more fields, so an emitter can copy its full JSON line into it.
All numbers are non-negative integers.

## 3. `G14-HW-PI-ZERO` Results

The RSS and CPU limits are the Target values of [ADR-0002](../adr/0002-sbc-architecture.md).
Sample the display process from outside, through `/proc/<pid>`.
The `pn-sbc-g14-bench` process measures only itself, so it cannot supply this record.

| Field | Rule | Source |
| :--- | :--- | :--- |
| `passed` | `true` | Emitter verdict. |
| `idle_secs` | `>= 60` | Dormant window. |
| `idle_rss_bytes` | `1` to `32 MiB`, a multiple of `1024` | `VmRSS` in `/proc/<pid>/status`. |
| `dormant_cpu_millipct` | `<= 500` | CPU ticks in `/proc/<pid>/stat`. |
| `idle_voluntary_ctxt_switches` | `0` | Change of `voluntary_ctxt_switches` in the dormant window. |
| `flood_source` | `uinput` | Real evdev input path. |
| `flood_hz` | `30` | Injector rate. |
| `flood_secs` | `>= 10` | Flood duration. |
| `flood_cpu_millipct` | `<= 5000` | CPU of the display process in the flood. |

`/proc/<pid>/status` counts context switches for the main thread only.
Sum `voluntary_ctxt_switches` over all files `/proc/<pid>/task/<tid>/status`.
A sum of `0` is the external proof of zero idle timers.

## 4. `G13-HW-KMS-SOAK` Results

| Field | Rule |
| :--- | :--- |
| `passed` | `true` |
| `kms_device` | A `/dev/dri/card` node. |
| `kms_has_c8`, `kms_has_gamma_lut` | Boolean probe results. |
| `c8_flip_complete_events` | `>= 1000` if both probe results are `true`. Otherwise `0`. |
| `rgb565_flip_complete_events` | `>= 1000` |
| `c8_missed_vblanks`, `rgb565_missed_vblanks` | `0` |
| `c8_busy_write_rejects`, `rgb565_busy_write_rejects` | `0` |
| `post_lut_states_checked` | `48` |
| `post_lut_passed` | `true` |

A device without C8 scanout uses the `RGB565` fallback.
If the record shows no C8 scanout, remove the C8 claim from the gate threshold and documents.

## 5. Probe Fields

If `results` contains these fields, they must agree with the record.

| Field | Required value |
| :--- | :--- |
| `hardware_model` | Equals `hardware.model`. |
| `mem_total_bytes` | Equals `hardware.mem_total_bytes`. |
| `physical_pi_zero_2w`, `physical_kms_drm` | `measured` |
| `idle_timers` (`G14`) | `0` |

## 6. Fail-Closed Rules

* A string that contains a template or emulation marker fails. Examples: `<`, `TBD`, `QEMU`, `headless`, `synthetic`.
* A duplicate key, a float, a negative number, or a control character fails.
* Any other file in `.srx/evidence/` fails. A symlink fails.
* A record that is present must be valid, also while its gate is in `roadmap_gates`.
* A `roadmap_gates` hardware entry cannot have status `pass`.
* The deferred row must stay while its gate is in `roadmap_gates`.
* A live hardware gate needs status `pass`, its record path as `evidence`, and no deferred row.
* A deferred row counts only in the visible `| ID |` register table.
* `.srx/gates.yaml` gate sections accept only `- id:`, `wave`, `status`, `threshold`, and `evidence` lines. Each value is one double-quoted line.

The validator cannot prove that a device produced the values.
The operator is accountable for the values through the signed commit and its review.

## 7. Promotion Procedure

1. Build and measure a commit of `main` on the device.
2. Write the record to its path in Section 1.
3. Run `cargo xtask gates check`. A shallow clone needs its full history first.
4. Move the gate entry from `roadmap_gates` to `live_gates`.
5. Set `status: "pass"` and set `evidence` to the record path.
6. Replace the `threshold` text with the `Measured` hardware and command.
7. Delete the deferred row from `DEFERRED.md`.
8. Update the gate counts in [learn/manager.md](../learn/manager.md) and the plan task.
9. Run `cargo xtask docs sync`, `cargo xtask docs check`, and `cargo xtask gates check`.
10. Make one signed commit.

A promoted hardware gate needs no ID in `crates/pn-shell/src/gates.rs`, because its record is the proof.
