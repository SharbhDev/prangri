# ADR-0005: Portable Namespace Boundary and Self-Enforcing Site Governance

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-22
* **Scope:** `pn-*` vs. `srx-*` naming, `Prangri`/`Shulni` spelling, split Trinity brand ownership, and `pn-site` governance checks
* **Related:** [Sharbh ADR-0033](https://github.com/Tantrh/sharbh/blob/main/adr/0033-mandrh.md) (four-pillar `Sharbh Vyuha` taxonomy and `24`-theme / `48`-state brand parity)

## Context

Prangri mixes two naming prefixes (`pn-*` crates alongside `srx-gui` and `srx-sbc` binaries and `SrxDisplayList` types). External readers cannot tell which layers are portable toolkit contracts and which layers are Sharbh host adapters.

Prangri also lacked constitutional principles, a Git-native backlog, toolkit dossiers, and brand documentation. Duplicating Sharbh's seven-tool `xtask` suite or copying all 22 Trinity theme families would create drift between `Tantrh/sharbh` and `Tantrh/prangri`.

## Decision

1. **Strict namespace boundary:**
   * Use `pn-*` for portable Prangri toolkit crates, public module names, and standalone package identities.
   * Use `srx-*` for Sharbh host binaries, Sharbh `StranglerSeam` adapters, and Sharbh-coupled ABI headers (`srx-sbc`, `srx-gui`, `srx-kit`).
   * Keep legacy type names such as `SrxDisplayList` aliased during compatibility windows until `v0.3.0` migration cleans them up.
2. **Canonical spelling:** Use `Prangri` (`pn`) and `Shulni` (`sn` / `.sn`) in all code, specs, and user-facing docs. The `pn` root replaced the earlier `pg` root on 2026-12-23 to avoid collision with PostgreSQL (`pg`). Keep classical *Pratyangira* and *Shulini* references strictly inside origin and iconography sections.
3. **Split Trinity brand ownership:**
   * Keep `brand/themes/prangri.toml` intact as the flat theme file parsed by `pn-site`.
   * Own `brand/tokens.toml` strictly for the `prangri` wing manifest, sealed Safety Capsule colors, and `RGB565`/`C8` hardware quantization contracts.
   * Reference `Tantrh/sharbh/brand/tokens.toml` as the canonical owner of the other nine Trinity theme families. Do not fork all 22 themes into this repository.
   * Keep visual brand documentation in `brand/DESIGN.md` and `brand/ICONOGRAPHY.md`. Do not create a competing `design/brand.md`.
4. **Self-enforcing `pn-site check` governance:** Extend `crates/pn-site` (zero new external Cargo crates) to validate:
   * Plan DAG acyclicity and foreign-key integrity across `plan/epics/*.md` and `plan/tasks/*.md`.
   * Required ASD-STE100 metadata headers across authored canon directories.
   * Primary hex anchor parity between `brand/tokens.toml` and `brand/themes/prangri.toml`.
   * Existing checks: zero `.js`/`.mjs`/`.wasm`, zero broken links, unique `<title>`, `<= 153,600 B` gzip per page, and `<= 12 MiB` site total.
5. **Corpus-bounded machine index:** Keep `llms-full.txt` scoped to core normative docs (`design/`, `specs/`, `adr/`, `principles/`). Exclude per-toolkit `dossiers/` and individual `plan/tasks/` files so total site output stays far below `12 MiB`.

## Consequences

* First-time engineers can separate portable `pn-*` crates from Sharbh `srx-*` host binaries immediately.
* Zero extra Cargo dependencies or separate `pn-xtask` binaries are required to keep docs, plan DAGs, and brand tokens synchronized.
* Trinity theme ownership remains single-source across `sharbh` and `prangri`.

## Cross-References

* [ADR Index](./README.md)
* [Brand Design System](../brand/DESIGN.md)
* [Iconography Specification](../brand/ICONOGRAPHY.md)
* [Portal Design](../design/portal.md)
* [Development Workflows](../design/workflows.md)
