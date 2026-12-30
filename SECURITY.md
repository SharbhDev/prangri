# Security Policy

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9

## Supported Versions

Prangri is at version `0.0.1`. Security reports apply to `main` and active specifications.

| Version | Supported |
| :--- | :--- |
| `main` (`0.0.1`) | Yes |

## Report a Vulnerability

Do not open a public issue for a security vulnerability. Send details privately to `sarvex.jatasra@gmail.com` with subject `[SECURITY] Prangri`.

## Security Scope

* Memory safety, parser bounds, and fail-closed defaults for the scene graph, GPU compositor, layout engine, accessibility tree, and Safety Capsules.
* Supply-chain or license violations against [AGENTS.md](./AGENTS.md).
* Device access by the SBC kiosk, as [Device Scope](#device-scope) describes.

## Device Scope

This section covers `pn-ffi --features sbc-kms`, `srx-sbc-kms`, `examples/sbc-kiosk/`, and the `pn-sbc` configuration parser.
No run of this code on a DRM device is recorded. Issue `#316` tracks that run.

### Privileges

* The kiosk needs no root, no setuid bit, and no Linux capability.
* The kiosk user needs the `video` group for the DRM node and the `input` group for keyboards.
* The VT requests need the console VT of the user. They fail from an SSH session.
* Do not run the kiosk with `sudo`.

### DRM Master

* The kiosk takes DRM master on one node. The default is `/dev/dri/card0`. `SRX_DRM_DEVICE` changes it.
* It drops master on a switch to another VT and takes it again on the return.
* It restores the saved CRTC on exit.
* The node path must be absolute, without `..`, and not a symlink.
* The DRM master controls all screen content. This includes each Safety Capsule.
* Another process of the `video` group can take master when no process holds it. Use a dedicated user.

### Input Devices

* The kiosk opens only the `--input` paths, read-only, at most eight.
* Each path must be `/dev/input/eventN` and not a symlink.
* The kiosk does not take an exclusive grab. Other readers of the node see the same keys.
* A member of the `input` group can read all input devices. A hostile process of that user can record keys.
* While the VT guard is active, the console keyboard is off.
* **Keys also reach the console when the VT guard is not active.** A login shell there receives them.
* `sbc-kiosk` stops when it cannot start the VT guard, unless you give `--allow-no-vt`.
* `srx-sbc-kms --run` only prints a warning when the default VT setup fails. Run it from the console.
* Attacks with physical access, hostile USB devices, and kernel SysRq are outside this scope.

### Exit and Recovery

* `SIGTERM` and `SIGINT` restore the CRTC and the console.
* `SIGKILL`, `SIGHUP`, and power loss do not. The console can stay blank until a reboot.

### Configuration File

* The parser treats the file as untrusted input and fails closed.
* It reads at most 4096 bytes of printable ASCII and tabs.
* It rejects unknown keys, duplicate keys, invalid values, symlinks, directories, FIFOs, and device nodes.
* Error messages give a line number and never repeat bytes from the file.
* Let only `root` write the file and its directory.

### What to Report

Report a path check bypass, a privilege gain, or a parser that crashes or accepts invalid input.
Also report keys that reach the console while the VT guard is active.

## Signing Fingerprints and Provenance Notes

* **Maintainer SSH signing key fingerprints:** `SHA256:WwQ2rJYJd1x9u6KG1Fe/2yxGG1XXIxbY4cH+xewWaSQ` and `SHA256:WJJJhe2BpwfB08UfMJWYwkeg7WxATwK17Uess1e0F8A` (`.srx/allowed_signers`, ED25519).
* **Org CI file-signing key fingerprint:** `SHA256:vvuveqj20Vy/qoFvVnAXWcQRAJhBMaN4GwdG2GHWD3k` (`.srx/allowed_signers`, ED25519, `file` namespace only).
* **IP/License contamination reports:** Email `sarvex.jatasra@gmail.com` with subject `[PROVENANCE] Prangri`.
* **Historical identity note (`OQ-S3`):** Commit `6ccb536` (2026-12-21, 5 doc files, 7 lines) carries `sarvex@ethara.ai` and is preserved intact to avoid history spoliation while waiver review proceeds offline.
