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

## Signing Fingerprints and Provenance Notes

* **Maintainer SSH signing key fingerprints:** `SHA256:WwQ2rJYJd1x9u6KG1Fe/2yxGG1XXIxbY4cH+xewWaSQ` and `SHA256:WJJJhe2BpwfB08UfMJWYwkeg7WxATwK17Uess1e0F8A` (`.srx/allowed_signers`, ED25519).
* **Org CI file-signing key fingerprint:** `SHA256:vvuveqj20Vy/qoFvVnAXWcQRAJhBMaN4GwdG2GHWD3k` (`.srx/allowed_signers`, ED25519, `file` namespace only).
* **IP/License contamination reports:** Email `sarvex.jatasra@gmail.com` with subject `[PROVENANCE] Prangri`.
* **Historical identity note (`OQ-S3`):** Commit `6ccb536` (2026-12-21, 5 doc files, 7 lines) carries `sarvex@ethara.ai` and is preserved intact to avoid history spoliation while waiver review proceeds offline.
