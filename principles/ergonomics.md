# P-09: Calm Tiling and Universal Accessibility

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Normative
* **Standard:** ASD-STE100 Issue 9
* **Precedence:** Rank 4 — Human Experience
* **Scope:** `AccessKit` coalescing, `48`-state `CVD` `ΔE_OK >= 0.12`, CJK IME safety, typed text offsets, and `0 ms` reduced motion.
* **References:** [Principles Index](./README.md) | [Brand Design](../brand/DESIGN.md) | [Defaults](../features/defaults.md) | [Sharbh P-14](https://github.com/Tantrh/sharbh/blob/main/principles/ergonomics.md)

## 1. Normative Rule

Prangri interfaces stay calm, predictable, keyboard-first, and accessible out of the box. Every visual signal remains legible for low-vision, colorblind, screen-reader, and CJK IME users across all themes and quantized displays.

* **WCAG 2.1 and `CVD` floors:** Standard themes require `>= 4.5:1` text contrast and `>= 3.0:1` graphics/focus-ring contrast; high-contrast themes require `>= 7.0:1` text contrast. All `cvd_safe` states satisfy Machado (2009) `ΔE_OK >= 0.12` even after `RGB565`/`C8` quantization.
* **Typed text offsets and IME safety (`VER-SURF-36`):** Separate `ByteOffset`, `CharOffset`, and `Utf16UnitOffset` at the type level. Freeze `BufferRev` during active CJK IME `preedit`.
* **Coalesced `AccessKit` updates (`VER-SURF-06`):** Flush interactive input at `0 ms` and coalesce high-frequency stream output to `<= 15 Hz`.
* **Motion caps:** Respect `prefers-reduced-motion` (`0 ms`), keep transitions within `120–200 ms`, and cap flash rates at `<= 3 Hz`.

## 2. Mechanism and Crate Bindings

* **Owned crates (`>= 2`):** `pn-core` (`A11yCoalescer`, `A11yNodeSpec`), `pn-layout` (`ByteOffset`/`CharOffset`/`Utf16UnitOffset`, CJK/ZWJ/BiDi promotion), `pn-widgets` (`CodeEditorWidget`, `UnifiedDiffWidget` with `+`/`-`/`@` sigils, `CommandPaletteWidget`), and `pn-sbc` (`G13` 48-state palette audit, `FocusRing`).

## 3. Enforcement Gates

| Gate | Status | Check |
| :--- | :--- | :--- |
| `VER-SURF-06` widgets, a11y, palette, TV | Live | `srx-gui gates --json` |
| `VER-SURF-36` typed text offsets | Live | `srx-gui gates --json` |
| `G13` 48-state quantized contrast audit | Live | `srx-gui gates --json` |
| Real OS CJK IME and `1x`-DPI legibility | Planned (`< 200 LOC` spike) | `plan/tasks/t-pn04-ime-dpi-spike.md` |

## 4. Refused Anti-Patterns

* Treating UTF-8 byte indices as UTF-16 code units or grapheme clusters.
* Using decorative animations when `reduced_motion` is enabled or exceeding `3 Hz` flashing.
* Relying on color without `+`/`-`/`@` or `[LOW]`/`[MED]`/`[HIGH]`/`[BLKD]` text sigils.

## 5. Trade-Offs and Conflict Precedence

* **Accepted cost:** Typed text offsets and per-line BiDi/CJK promotion add slight conversion logic compared to ASCII-only indexing.
* **Conflict precedence:** Under `M-01`, `P-09` holds Rank 4 and yields to `P-03` modal rules, `P-04` honesty, and `P-07` latency caps.

## 6. Cross-References

* [brand/tokens.toml](../brand/tokens.toml) · [brand/ICONOGRAPHY.md](../brand/ICONOGRAPHY.md) · [design/journeys.md](../design/journeys.md)

## 7. Evidence and Limits

| Role | Citation | Tier | Key Finding or Limit |
| :--- | :--- | :--- | :--- |
| Supporting | [Card, Robertson & Mackinlay (1991)](https://doi.org/10.1145/108844.108874) | `T1` | Sub-`100 ms` interactive feedback preserves human cognitive flow during editing. |
| Supporting | [Unicode UAX #29](https://unicode.org/reports/tr29/) | `T2` | Grapheme boundaries diverge from UTF-8 bytes and UTF-16 units in complex scripts. |
| Supporting | [AccessKit](https://github.com/AccessKit/accesskit) | `T5` | Retained OS accessibility trees cut per-frame IPC overhead via delta updates. |
| Limit | [DEFERRED.md](../DEFERRED.md) | `T5` | Native CJK IME `preedit` behavior on macOS, Linux, and Windows needs live spike tests. |
