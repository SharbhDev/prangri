//! Form fields retain their value and validation feedback on each surface.

use pn_core::{
    A11yStateFlags, AriaMirrorBuilder, KeyModifiers, Rect, SrxDisplayList, WidgetEvent, WidgetId,
    WidgetKey,
};
use pn_sbc::SbcThemeId;
use pn_widgets::{FormField, HitMap, PaintContext, RenderContext, SurfaceProfile, WidgetAction};

#[test]
fn edited_value_and_error_reach_each_surface_and_aria() {
    let id = WidgetId(7);
    let mut field = FormField::new(id, "Email", "a");
    field.handle_event(&WidgetEvent::FocusChanged { focused: Some(id) });
    assert_eq!(
        field.handle_event(&WidgetEvent::Key {
            key: WidgetKey::Char('@'),
            modifiers: KeyModifiers::none(),
            now_ms: 1,
        }),
        WidgetAction::TextChanged { widget_id: id }
    );
    for profile in [
        SurfaceProfile::MobileTablet,
        SurfaceProfile::Tv10Foot,
        SurfaceProfile::Sbc512MiB,
        SurfaceProfile::WebAria,
        SurfaceProfile::WebCanvas,
        SurfaceProfile::Desktop,
    ] {
        let invalid = field.clone().with_error("Missing domain");
        assert!(
            field.format_for_surface(profile).contains("a@"),
            "{profile:?}"
        );
        let text = invalid.format_for_surface(profile);
        assert!(
            text.contains("a@") && text.contains("Missing domain"),
            "{profile:?}"
        );

        let render = RenderContext::new(SbcThemeId::PrangriDark, profile, true, 0);
        let mut list = SrxDisplayList::new();
        let mut glyphs = String::new();
        let mut shaped = Vec::new();
        let mut hits = HitMap::new();
        let mut aria = AriaMirrorBuilder::new();
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyphs,
            &mut shaped,
            &mut hits,
            Some(&mut aria),
            &render,
        );
        assert!(invalid.paint(&mut ctx, Rect::new(0, 0, 800, 64)).is_ok());
        assert!(ctx.finalize().is_ok());
        let snapshot = aria.finish();
        let node = &snapshot.nodes[0];
        assert_eq!(node.label, "Email");
        assert_eq!(node.value_text, "a@");
        assert!(node.flags.contains(A11yStateFlags::INVALID));
        assert_eq!(node.description, "Missing domain");
    }
}
