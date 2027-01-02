# Prangri Design Documents

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9

This directory stores vision briefs, architecture designs, roadmaps, GTM strategy, workflows, journeys, and competitive audits for **Prangri (`pn`)**. Visual brand docs live under [brand/](../brand/DESIGN.md).

| Document | Status | Contents |
| :--- | :--- | :--- |
| [prangri.md](./prangri.md) | Active | Vision brief, namespace rules, `Target` vs. `Measured` contract, SWOT, STRIDE, and FMEA. |
| [landscape.md](./landscape.md) | Active | Competitive synthesis of 33 dossiers (zero pending watchlist projects) across six surfaces. |
| [architecture.md](./architecture.md) | Active | Layered Rust-to-Shulni (`.sn`) topology, `pn-ffi` leaf, and flat-slab C11 ABI design. |
| [roadmap.md](./roadmap.md) | Active | Release roadmap (`v0.0.1` to `v1.0.0`), `SN-PREREQ-1..3`, and crate retirement matrix. |
| [gtm.md](./gtm.md) | Active | Four-phase GTM wedge strategy, competitive TCO table, JTBD personas, and switching costs. |
| [business.md](./business.md) | Proposed | Act-2 business model, zero-royalty `Apache-2.0` boundary, `G14`-gated pricing, and commercial risk frameworks. |
| [workflows.md](./workflows.md) | Active | Worktree lifecycle, deterministic gates, `pn-site check` governance, and SHA-pinned CI. |
| [journeys.md](./journeys.md) | Active | Eight end-to-end developer and six-surface user journeys. |
| [renderer.md](./renderer.md) | Approved | GPU renderer architecture, `StranglerSeam`, and `W1`–`W5` plan. |
| [sbc.md](./sbc.md) | Active | Low-memory SBC GUI architecture, Misery Floor budgets, and `G13`/`G14` gates. |
| [portal.md](./portal.md) | Approved | Dedicated pure-Rust static website (`pn-site`) and `prangri.dev` architecture. |
| [arcade.md](./arcade.md) | Proposed | Standalone procedural 3D WebGL2 arcade (`pn-arcade`) and `CAPSULE: OCCLUDE` design. |
| [agentic-ui-hardening.md](./agentic-ui-hardening.md) | Implemented | Phase 0 remediation, Dossier Batch 1, Wave 3 retirement gate, and ADR-0008 design. |
| [wave3-oracle-retirement.md](./wave3-oracle-retirement.md) | Proposed | Gated post-soak Wave 3 Rust oracle submodule retirement plan, `SBC_SLAB` vs. `DESKTOP_ARENA` matrix, and rollback protocol. |
| [component-architecture.md](./component-architecture.md) | Proposed | Three-layer zero-dependency `pn-widgets` component architecture, single visual authority, 6-surface degradation, and Milestones M0–M4 plan. |
| [component-m3b-addendum.md](./component-m3b-addendum.md) | Active | Demand-driven `M3B` controls addendum (Batches 1–12, 60 widgets): `ToggleControl`, `SelectControl`, `TreeView`, `StatusToastBar`, `ThemeCvdPicker`, `ProgressMeter`, `BreadcrumbTrail`, `AccordionGroup`, `DataTable`, `DialogSheet`, `NumericStepper`, `ChipGroup`, `ContextMenu`, `LogStreamViewer`, `ShortcutHelpSheet`, `RangeSlider`, `RadioGroup`, `PaginationBar`, `PropertyInspector`, `AlertBanner`, `TextArea`, `Combobox`, `SegmentedControl`, `TooltipPopover`, `KpiStatCard`, `SplitDivider`, `TabPanelContainer`, `StepperWizard`, `SearchFilterBar`, `EmptyStateCard`, `CalendarGrid`, `ColorSwatchPicker`, `DrawerSheet`, `TerminalPane`, `KanbanBoard`, `TimeInput`, `RatingControl`, `HotkeyRecorder`, `NotificationCenter`, `MetricBarChart`, `PinCodeInput`, `AvatarBadge`, `SkeletonPlaceholder`, `MarkdownViewer`, `FileDropZone`, `MeterGauge`, `TagInput`, `CollapsibleSection`, `CommandBar`, `TimelineFeed`, `DualRangeSlider`, `CopyableCodeChip`, `LinkButton`, `TransferList`, `JsonTreeInspector`, `RadialGaugeStrip`, `ComparisonMatrix`, `BentoGrid`, `PipelineFlowDiagram`, and `IslandCtaCard`. |
| [rust-host-shulni-exit.md](./rust-host-shulni-exit.md) | Proposed | Trimmed `e-pn11` (`ADR-0013`) CPU-first `pn-ffi` `DesktopHost` spike, scoped `deny.desktop-host.toml`, three-OS CI, and deferred follow-on milestones. |
| [morph.md](./morph.md) | Accepted | Allocation-free `pn-core::morph` adaptive fidelity engine, `SealedSafety`, APCA scrim LUT, `G17`/`G18`, Wave 3 `.sn` parity, and `pn-site` proofs. |
| [blood-heroui-upgrades.md](./blood-heroui-upgrades.md) | Implemented | Staged 3-PR BloodHeroUI-derived upgrades re-baselined on `main`: dossier, `component-architecture.md` amendments, compositor hardening, and verification gates. |
| [design-system-and-pn-kit.md](./design-system-and-pn-kit.md) | Implemented | Phase-0/S1 pure-Rust default `DesignSystem`, verified 48-state CVD overlays, additive 10-op integer-SDF AA (`ADR-0014`), zero-alloc `pn_core::glyph`, and `pn_web`-backed `/play/studio/`. |
| [pn-kit-and-host-abi.md](./pn-kit-and-host-abi.md) | Implemented | Export facade `crates/pn-kit`, six-surface `OsSurfaceLeafV1` C11 ABI, `FfiFaultRing`, shelf-packed `R8` `GlyphAtlas`, `ThemePackV1`, and `Q16.16` APCA/OKLab LUTs. |
| [brainstorm.md](./brainstorm.md) | Superseded by [prangri.md](./prangri.md) | Initial 2026-12-22 brainstorm synthesis, 7-lens critique resolution, TRIZ contradictions, IFR, and weighed alternatives. |
| [gui.md](./gui.md) | Superseded by [renderer.md](./renderer.md) | Legacy audit of 29 Rust GUI libraries and benchmark criteria. |
| [assurance.md](./assurance.md) | Implemented | Preventive GUI and trusted-chrome assurance (`PN-ASSURE-01..06`): occlusion isolation, `0x0008` taint banners, glyph guards, `pn-ffi` bounds, and `pn-xtask` liveness gates. |
| [usability.md](./usability.md) | Accepted | Usability review, narrowed desktop preview contract, closed `0.x` allowlist, hello-world, and first-hour receipt (`ADR-0016`). |
| [graphics.md](./graphics.md) | Draft | Resolved EGM design for `Gfx-M1` `BackdropLeaf`, Two-Regime presentation, opacity guardrails, and non-normative `Gfx-M2`/`Gfx-M3` roadmap. |
| [graphics-review.md](./graphics-review.md) | Resolved | Consolidated 5-stage review report for [graphics.md](./graphics.md) (`8` Blockers, `7` Majors, `4` Nits resolved). |
| [xr.md](./xr.md) | Implemented (`pn-seam` DTOs; peer post-`Gfx-M2`) | Quarantined post-`Gfx-M2` external ambient spatial XR peer protocol (`xr_peer_v1`, Capability `#18`), `P-06 §4` zero-3D-in-Track-A boundary, `inv-4`/`inv-8` mutation firewall, and `pn-seam` IPC DTOs. |
| [shadcn.md](./shadcn.md) | Active | Clean-room map from public shadcn/ui component names to Prangri catalog IDs across six surfaces. |
