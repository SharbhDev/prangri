use std::collections::BTreeSet;

use super::*;

#[test]
fn catalog_ids_are_unique_and_cover_six_surfaces() {
    let mut seen = BTreeSet::new();
    for spec in WIDGET_CATALOG {
        assert!(seen.insert(spec.id), "duplicate catalog id: {}", spec.id);
        for col in [
            spec.desktop,
            spec.web_canvas,
            spec.web_aria,
            spec.mobile_tablet,
            spec.tv_10ft,
            spec.sbc_512mib,
        ] {
            assert!(!col.is_empty(), "empty surface cell on {}", spec.id);
        }
    }
}
