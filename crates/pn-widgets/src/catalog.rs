//! Single Rust source of truth for the `pn-widgets` component catalog (`ADR-0010`).

use pn_core::A11yRole;

/// Shulni migration tier for one catalog entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ShulniTier {
    Host,
    Wave3Parity,
}

/// Six-surface catalog metadata for one widget or primitive module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WidgetSpec {
    pub id: &'static str,
    pub layer: &'static str,
    pub milestone: &'static str,
    pub shulni_tier: ShulniTier,
    pub primary_role: A11yRole,
    pub desktop: &'static str,
    pub web_canvas: &'static str,
    pub web_aria: &'static str,
    pub mobile_tablet: &'static str,
    pub tv_10ft: &'static str,
    pub sbc_512mib: &'static str,
}

/// Canonical widget catalog verified by unit tests (unique IDs, six surfaces complete).
pub const WIDGET_CATALOG: &[WidgetSpec] = &[
    WidgetSpec {
        id: "primitives.context",
        layer: "primitives",
        milestone: "M1",
        shulni_tier: ShulniTier::Host,
        primary_role: A11yRole::Region,
        desktop: "Full",
        web_canvas: "Full",
        web_aria: "Mirror",
        mobile_tablet: "DEG-MOB-SHEET",
        tv_10ft: "DEG-TV-DPAD",
        sbc_512mib: "DEG-SBC-QUANT",
    },
    WidgetSpec {
        id: "primitives.input",
        layer: "primitives",
        milestone: "M1",
        shulni_tier: ShulniTier::Host,
        primary_role: A11yRole::Region,
        desktop: "Full",
        web_canvas: "Full",
        web_aria: "Mirror",
        mobile_tablet: "DEG-MOB-SHEET",
        tv_10ft: "DEG-TV-DPAD",
        sbc_512mib: "DEG-SBC-QUANT",
    },
    WidgetSpec {
        id: "primitives.focus",
        layer: "primitives",
        milestone: "M1",
        shulni_tier: ShulniTier::Host,
        primary_role: A11yRole::Region,
        desktop: "Full",
        web_canvas: "Full",
        web_aria: "Mirror",
        mobile_tablet: "DEG-MOB-SHEET",
        tv_10ft: "DEG-TV-DPAD",
        sbc_512mib: "DEG-SBC-QUANT",
    },
    WidgetSpec {
        id: "primitives.text_edit",
        layer: "primitives",
        milestone: "M1",
        shulni_tier: ShulniTier::Host,
        primary_role: A11yRole::TextInput,
        desktop: "Full",
        web_canvas: "Full",
        web_aria: "Mirror",
        mobile_tablet: "DEG-MOB-SHEET",
        tv_10ft: "ReadOnly",
        sbc_512mib: "DEG-SBC-QUANT",
    },
    WidgetSpec {
        id: "primitives.viewport",
        layer: "primitives",
        milestone: "M1",
        shulni_tier: ShulniTier::Wave3Parity,
        primary_role: A11yRole::Region,
        desktop: "Full",
        web_canvas: "Full",
        web_aria: "Mirror",
        mobile_tablet: "DEG-MOB-SHEET",
        tv_10ft: "DEG-TV-DPAD",
        sbc_512mib: "DEG-SBC-QUANT",
    },
    WidgetSpec {
        id: "composites.code_editor",
        layer: "composites",
        milestone: "M3A",
        shulni_tier: ShulniTier::Wave3Parity,
        primary_role: A11yRole::TextInput,
        desktop: "Full",
        web_canvas: "Full",
        web_aria: "DEG-WEB-ARIA",
        mobile_tablet: "DEG-MOB-SHEET",
        tv_10ft: "ReadOnly",
        sbc_512mib: "DEG-SBC-QUANT",
    },
    WidgetSpec {
        id: "composites.unified_diff",
        layer: "composites",
        milestone: "M3A",
        shulni_tier: ShulniTier::Wave3Parity,
        primary_role: A11yRole::Pane,
        desktop: "Full",
        web_canvas: "Full",
        web_aria: "DEG-WEB-ARIA",
        mobile_tablet: "DEG-MOB-SHEET",
        tv_10ft: "ReadOnly",
        sbc_512mib: "DEG-SBC-QUANT",
    },
    WidgetSpec {
        id: "composites.command_palette",
        layer: "composites",
        milestone: "M3A",
        shulni_tier: ShulniTier::Wave3Parity,
        primary_role: A11yRole::ModalDialog,
        desktop: "Full",
        web_canvas: "Full",
        web_aria: "DEG-WEB-ARIA",
        mobile_tablet: "DEG-MOB-SHEET",
        tv_10ft: "DEG-TV-DPAD",
        sbc_512mib: "DEG-SBC-QUANT",
    },
    WidgetSpec {
        id: "composites.safety_capsule_card",
        layer: "composites",
        milestone: "M3A",
        shulni_tier: ShulniTier::Wave3Parity,
        primary_role: A11yRole::SafetyBanner,
        desktop: "Full",
        web_canvas: "Full",
        web_aria: "DEG-WEB-ARIA",
        mobile_tablet: "DEG-MOB-SHEET",
        tv_10ft: "DEG-TV-DPAD",
        sbc_512mib: "DEG-SBC-QUANT",
    },
    WidgetSpec {
        id: "composites.tile_wallboard",
        layer: "composites",
        milestone: "M3A",
        shulni_tier: ShulniTier::Wave3Parity,
        primary_role: A11yRole::Tile,
        desktop: "Full",
        web_canvas: "Full",
        web_aria: "DEG-WEB-ARIA",
        mobile_tablet: "DEG-MOB-SHEET",
        tv_10ft: "Full",
        sbc_512mib: "DEG-SBC-QUANT",
    },
    WidgetSpec {
        id: "composites.plan_checklist",
        layer: "composites",
        milestone: "M3A",
        shulni_tier: ShulniTier::Host,
        primary_role: A11yRole::Pane,
        desktop: "Full",
        web_canvas: "Full",
        web_aria: "DEG-WEB-ARIA",
        mobile_tablet: "DEG-MOB-SHEET",
        tv_10ft: "ReadOnly",
        sbc_512mib: "DEG-SBC-QUANT",
    },
    WidgetSpec {
        id: "composites.thread_timeline",
        layer: "composites",
        milestone: "M3A",
        shulni_tier: ShulniTier::Host,
        primary_role: A11yRole::Pane,
        desktop: "Full",
        web_canvas: "Full",
        web_aria: "DEG-WEB-ARIA",
        mobile_tablet: "DEG-MOB-SHEET",
        tv_10ft: "ReadOnly",
        sbc_512mib: "DEG-SBC-QUANT",
    },
    WidgetSpec {
        id: "composites.ambient_usage_badge",
        layer: "composites",
        milestone: "M3A",
        shulni_tier: ShulniTier::Host,
        primary_role: A11yRole::Status,
        desktop: "Full",
        web_canvas: "Full",
        web_aria: "DEG-WEB-ARIA",
        mobile_tablet: "DEG-MOB-SHEET",
        tv_10ft: "ReadOnly",
        sbc_512mib: "DEG-SBC-QUANT",
    },
    WidgetSpec {
        id: "composites.fidelity_control",
        layer: "composites",
        milestone: "M3A",
        shulni_tier: ShulniTier::Host,
        primary_role: A11yRole::Slider,
        desktop: "Full",
        web_canvas: "Full",
        web_aria: "DEG-WEB-ARIA",
        mobile_tablet: "DEG-MOB-SHEET",
        tv_10ft: "DEG-TV-DPAD",
        sbc_512mib: "DEG-SBC-QUANT",
    },
];

#[cfg(test)]
mod tests {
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
}
