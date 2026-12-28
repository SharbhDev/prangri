# P-03: Unoccludable Safety Capsules and Risk Visibility

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Normative
* **Standard:** ASD-STE100 Issue 9
* **Precedence:** Rank 1 — Hard Boundary
* **Scope:** `INV-GUI-08` non-occlusion, Band 2 focus trap, and sealed 48-state WCAG/CVD Safety Capsule palettes.
* **References:** [Principles Index](./README.md) | [Brand Design](../brand/DESIGN.md) | [SBC Spec](../specs/sbc.md) | [Sharbh P-03](https://github.com/Tantrh/sharbh/blob/main/principles/consent.md)

## 1. Normative Rule

Security warnings, human-approval dialogs, and risk-tier badges must stay visible, unoccludable, colorblind-safe, and keyboard-reachable on every screen. Untrusted repository configs and embedded views must never spoof, hide, dim, or recolor a Safety Capsule.

* **Band 2 dominance:** Band 2 `SafetyModal` overlays strictly occlude Band 0 chrome, Band 1 viewports, and any embedded view.
* **Focus trap isolation:** When a `SafetyModal` opens, `KeybindingResolver` blocks global shortcuts from bypassing the decision dialog.
* **Non-color encoding:** Every risk tier carries an explicit text sigil (`[LOW]`, `[MED]`, `[HIGH]`, `[BLKD]`) in addition to contrast-verified colors.
* **Hardware palette sealing:** Reserve `C8` LUT slots `0..32` strictly for normal and `CVD` Safety Capsule banks on low-memory displays.

## 2. Mechanism and Crate Bindings

* **Owned crates (`>= 2`):** `pn-core` (`OverlayDispatcher`), `pn-platform` (`KeybindingResolver`), `pn-widgets` (`SafetyCapsuleCard`), `pn-sbc` (`SafetyBadgePod` and `G13` 48-state palette audit), and `pn-diff` (48-state swatch sheet proofs).

## 3. Enforcement Gates

| Gate | Status | Check |
| :--- | :--- | :--- |
| `INV-GUI-08` overlay occlusion | Live | `srx-gui gates --json` |
| `G13` 48-state WCAG/CVD audit | Live | `srx-gui gates --json` and `srx-sbc audit-themes` |
| `VER-SURF-66` swatch sheet proof | Live | `pn-diff` and `pn-site` build-time PNG proof |

## 4. Refused Anti-Patterns

* Drawing approval badges with color alone and no bracketed text marker.
* Letting untrusted theme files or embedded WebViews render on top of `SafetyModal`.
* Allowing global `Cmd`/`Ctrl` shortcuts to dismiss or approve a high-risk prompt accidentally.

## 5. Trade-Offs and Conflict Precedence

* **Accepted cost:** Reserving hardware `C8` palette slots reduces free colors available to decorative syntax themes.
* **Conflict precedence:** Under `M-01`, `P-03` holds Rank 1 and supersedes aesthetic halation caps (`P-09`) for ephemeral security modals.

## 6. Cross-References

* [brand/tokens.toml](../brand/tokens.toml) · [brand/ICONOGRAPHY.md](../brand/ICONOGRAPHY.md) · [design/prangri.md](../design/prangri.md)

## 7. Evidence and Limits

| Role | Citation | Tier | Key Finding or Limit |
| :--- | :--- | :--- | :--- |
| Supporting | [Saltzer & Schroeder (1975)](https://doi.org/10.1109/PROC.1975.9939) | `T1` | Unbypassable mediation motivates Band 2 occlusion and shortcut blocking. |
| Supporting | [Machado et al. (2009)](https://doi.org/10.1109/TVCG.2009.113) | `T1` | Physiological CVD simulation matrices verify color-blind distinction numerically. |
| Supporting | [W3C WCAG 2.1](https://www.w3.org/TR/WCAG21/) | `T2` | Contrast floors (`4.5:1`, `7.0:1`, `3.0:1`) and non-color indicators improve safety legibility. |
| Limit | [Ottosson (2020)](https://bottosson.github.io/posts/oklab/) | `T3` | Software LUT checks do not capture physical panel glare or uncalibrated TV viewing angles. |
