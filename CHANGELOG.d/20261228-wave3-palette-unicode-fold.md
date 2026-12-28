**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Changed

* Upgrade `wave3/pn_widgets/src/palette.sn` (`palette_score_item` and `palette_filter`) to full UTF-8 case-, diacritic-, combining-mark-, and 15-ligature-folded subsequence scoring matching `crates/pn-widgets/src/palette.rs::fuzzy_score` bit-for-bit, with zero ABI change to `wave3/pn_widgets/abi/pn_widgets.h`.
* Add C23, C++23, and `wave3_dual_run_parity` test coverage across Unicode labels (`Café`, `Cafe\u{0301}s`, `Straße`, `oﬃce`, `_Þorn`, `İstanbul`, `naïve`, `Æther`, `a×b`) and combining-mark-only queries.
