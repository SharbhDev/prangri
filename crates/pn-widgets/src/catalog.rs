//! Single Rust source of truth for the `pn-widgets` component catalog (`ADR-0010`).

mod foundation;
mod kit;
mod m3b;
#[cfg(test)]
mod tests;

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

use foundation::FOUNDATION_WIDGETS;
use kit::KIT_WIDGETS;
use m3b::M3B_WIDGETS;

const WIDGET_COUNT: usize = FOUNDATION_WIDGETS.len() + M3B_WIDGETS.len() + KIT_WIDGETS.len();

/// Joins the per-milestone tables into one table at compile time.
const fn join_catalog() -> [WidgetSpec; WIDGET_COUNT] {
    let mut all = [FOUNDATION_WIDGETS[0]; WIDGET_COUNT];
    let mut i = 0;
    let foundation_end = FOUNDATION_WIDGETS.len();
    let m3b_end = foundation_end + M3B_WIDGETS.len();
    while i < WIDGET_COUNT {
        all[i] = if i < foundation_end {
            FOUNDATION_WIDGETS[i]
        } else if i < m3b_end {
            M3B_WIDGETS[i - foundation_end]
        } else {
            KIT_WIDGETS[i - m3b_end]
        };
        i += 1;
    }
    all
}

/// Canonical widget catalog verified by unit tests (unique IDs, six surfaces complete).
pub const WIDGET_CATALOG: &[WidgetSpec] = &join_catalog();
