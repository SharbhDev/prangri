use pn_core::{Rect, WidgetEvent, WidgetId};
use pn_sbc::SbcThemeId;
use pn_widgets::WidgetAction;

use super::*;

#[test]
fn pn_assure_01_m3b_chrome_blocks_untrusted_events_when_safety_modal_active() {
    let mut chrome = WorkbenchM3bChrome::demo(SbcThemeId::SharbhDark, true);
    let focus_ev = WidgetEvent::FocusChanged {
        focused: Some(WidgetId(1)),
    };
    assert_eq!(
        chrome.handle_event_guarded(&focus_ev, true),
        WidgetAction::None
    );
    let modal = Rect::new(10, 10, 200, 100);
    assert_eq!(
        WorkbenchM3bChrome::clip_untrusted_slot(Rect::new(20, 20, 50, 50), &[modal]),
        None
    );
    assert_eq!(
        WorkbenchM3bChrome::clip_untrusted_slot(Rect::new(250, 10, 50, 50), &[modal]),
        Some(Rect::new(250, 10, 50, 50))
    );
}
