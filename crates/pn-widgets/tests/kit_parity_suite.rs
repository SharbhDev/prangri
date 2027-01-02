//! Six-surface paint and shadcn map coverage for kit widgets (`ADR-0020`).

use pn_core::{AriaMirrorBuilder, Rect, SrxDisplayList, WidgetId};
use pn_sbc::SbcThemeId;
use pn_widgets::{
    AlertDialog, AppSidebar, AspectRatioBox, AttachmentCard, BadgeTone, CalendarDate,
    CarouselPager, ChatBubble, ChatMarker, ChatMessage, CodeBlockPane, ContentCard,
    DatePickerField, DirectionScope, DropdownMenu, FieldLabel, FormField, HitMap, HoverCard,
    InputGroup, KbdChord, ListItemRow, MenuBar, MessageScroller, NativeSelect, NavigationMenu,
    OverlayPopover, PaintContext, QuestionnaireForm, RenderContext, SHADCN_PARITY_MAP,
    SeparatorRule, SpinnerIndicator, StatusBadge, SurfaceProfile, TextDirection, TracePanel,
    TypeBlock, TypeRole, WIDGET_CATALOG, catalog_id_for_shadcn,
};

const PROFILES: [SurfaceProfile; 6] = [
    SurfaceProfile::Desktop,
    SurfaceProfile::WebCanvas,
    SurfaceProfile::WebAria,
    SurfaceProfile::MobileTablet,
    SurfaceProfile::Tv10Foot,
    SurfaceProfile::Sbc512MiB,
];

fn paint_on_all_surfaces(mut paint: impl FnMut(&mut PaintContext<'_>) -> bool) {
    for profile in PROFILES {
        let render = RenderContext::new(SbcThemeId::PrangriDark, profile, true, 0);
        let mut list = SrxDisplayList::new();
        let mut glyph_buf = String::new();
        let mut shaped = Vec::new();
        let mut hit_map = HitMap::new();
        let mut aria = AriaMirrorBuilder::new();
        {
            let mut ctx = PaintContext::new(
                &mut list,
                &mut glyph_buf,
                &mut shaped,
                &mut hit_map,
                Some(&mut aria),
                &render,
            );
            assert!(paint(&mut ctx), "kit widget paint failed on {profile:?}");
            assert!(
                ctx.finalize().is_ok(),
                "kit paint finalize failed on {profile:?}"
            );
        }
        assert!(
            !hit_map.is_empty(),
            "kit widget registered no hit on {profile:?}"
        );
        assert!(
            !aria.finish().nodes.is_empty(),
            "kit widget emitted no ARIA on {profile:?}"
        );
    }
}

#[test]
fn shadcn_map_covers_every_public_name_and_catalog_id() {
    assert_eq!(SHADCN_PARITY_MAP.len(), 68);
    for entry in SHADCN_PARITY_MAP {
        assert_eq!(
            catalog_id_for_shadcn(entry.shadcn_name),
            Some(entry.catalog_id)
        );
        assert!(
            WIDGET_CATALOG
                .iter()
                .any(|spec| spec.id == entry.catalog_id),
            "missing catalog id {} for {}",
            entry.catalog_id,
            entry.shadcn_name
        );
    }
}

#[test]
fn kit_widgets_paint_on_six_surfaces() {
    let badge = StatusBadge::new(WidgetId(1), "Ready", BadgeTone::Pass);
    paint_on_all_surfaces(|ctx| badge.paint(ctx, Rect::new(0, 0, 120, 24)).is_ok());

    let label = FieldLabel::new(WidgetId(2), "Name").with_required(true);
    paint_on_all_surfaces(|ctx| label.paint(ctx, Rect::new(0, 0, 120, 24)).is_ok());

    let field = FormField::new(WidgetId(3), "Email", "a@b.c");
    paint_on_all_surfaces(|ctx| field.paint(ctx, Rect::new(0, 0, 160, 24)).is_ok());

    let group = InputGroup::new(WidgetId(4), "$", "12", ".00");
    paint_on_all_surfaces(|ctx| group.paint(ctx, Rect::new(0, 0, 160, 24)).is_ok());

    let select = NativeSelect::new(WidgetId(5), "OS", vec!["macOS".into(), "Linux".into()]);
    paint_on_all_surfaces(|ctx| select.paint(ctx, Rect::new(0, 0, 160, 24)).is_ok());

    let spinner = SpinnerIndicator::new(WidgetId(6), "Load");
    paint_on_all_surfaces(|ctx| spinner.paint(ctx, Rect::new(0, 0, 120, 24)).is_ok());

    let kbd = KbdChord::new(WidgetId(7), "Cmd+K");
    paint_on_all_surfaces(|ctx| kbd.paint(ctx, Rect::new(0, 0, 120, 24)).is_ok());

    let sep = SeparatorRule::new(WidgetId(8), "Rule", false);
    paint_on_all_surfaces(|ctx| sep.paint(ctx, Rect::new(0, 0, 120, 16)).is_ok());

    let aspect = AspectRatioBox::new(WidgetId(9), "Hero", 16, 9);
    assert_eq!(aspect.height_for_width(160), 90);
    paint_on_all_surfaces(|ctx| aspect.paint(ctx, Rect::new(0, 0, 160, 90)).is_ok());

    let ty = TypeBlock::new(WidgetId(10), "Title", TypeRole::Heading);
    paint_on_all_surfaces(|ctx| ty.paint(ctx, Rect::new(0, 0, 160, 24)).is_ok());

    let dir = DirectionScope::new(WidgetId(11), "Copy", TextDirection::Rtl);
    paint_on_all_surfaces(|ctx| dir.paint(ctx, Rect::new(0, 0, 120, 24)).is_ok());

    let card = ContentCard::new(WidgetId(12), "Card", "Body");
    paint_on_all_surfaces(|ctx| card.paint(ctx, Rect::new(0, 0, 160, 40)).is_ok());

    let alert = AlertDialog::new(WidgetId(13), "Delete", "This removes the file.", true);
    paint_on_all_surfaces(|ctx| alert.paint(ctx, Rect::new(0, 0, 180, 48)).is_ok());

    let drop = DropdownMenu::new(WidgetId(14), "More", vec!["A".into(), "B".into()], true);
    paint_on_all_surfaces(|ctx| drop.paint(ctx, Rect::new(0, 0, 140, 24)).is_ok());

    let hover = HoverCard::new(WidgetId(15), "User", "Profile", true);
    paint_on_all_surfaces(|ctx| hover.paint(ctx, Rect::new(0, 0, 140, 32)).is_ok());

    let pop = OverlayPopover::new(WidgetId(16), "Help", "Hint", true);
    paint_on_all_surfaces(|ctx| pop.paint(ctx, Rect::new(0, 0, 140, 32)).is_ok());

    let bar = MenuBar::new(WidgetId(17), "File", vec!["New".into()], true);
    paint_on_all_surfaces(|ctx| bar.paint(ctx, Rect::new(0, 0, 140, 24)).is_ok());

    let nav = NavigationMenu::new(WidgetId(18), "Docs", vec!["API".into()], true);
    paint_on_all_surfaces(|ctx| nav.paint(ctx, Rect::new(0, 0, 140, 24)).is_ok());

    let side = AppSidebar::new(WidgetId(19), "App", vec!["Home".into(), "Inbox".into()]);
    paint_on_all_surfaces(|ctx| side.paint(ctx, Rect::new(0, 0, 140, 48)).is_ok());

    let car = CarouselPager::new(WidgetId(20), "Slides", vec!["One".into(), "Two".into()]);
    paint_on_all_surfaces(|ctx| car.paint(ctx, Rect::new(0, 0, 140, 32)).is_ok());

    let date = DatePickerField::new(WidgetId(21), "Due", CalendarDate::new(2026, 12, 31));
    paint_on_all_surfaces(|ctx| date.paint(ctx, Rect::new(0, 0, 160, 24)).is_ok());

    let item = ListItemRow::new(WidgetId(22), "Inbox", "3 unread");
    paint_on_all_surfaces(|ctx| item.paint(ctx, Rect::new(0, 0, 160, 24)).is_ok());

    let code = CodeBlockPane::new(WidgetId(23), "let x = 1;");
    paint_on_all_surfaces(|ctx| code.paint(ctx, Rect::new(0, 0, 160, 24)).is_ok());

    let msg = ChatMessage::new(WidgetId(24), "Hello");
    paint_on_all_surfaces(|ctx| msg.paint(ctx, Rect::new(0, 0, 160, 24)).is_ok());

    let bubble = ChatBubble::new(WidgetId(25), "Hi");
    paint_on_all_surfaces(|ctx| bubble.paint(ctx, Rect::new(0, 0, 160, 24)).is_ok());

    let attach = AttachmentCard::new(WidgetId(26), "notes.txt");
    paint_on_all_surfaces(|ctx| attach.paint(ctx, Rect::new(0, 0, 160, 24)).is_ok());

    let marker = ChatMarker::new(WidgetId(27), "Today");
    paint_on_all_surfaces(|ctx| marker.paint(ctx, Rect::new(0, 0, 120, 24)).is_ok());

    let scroll = MessageScroller::new(WidgetId(28), "Chat", vec!["A".into(), "B".into()]);
    paint_on_all_surfaces(|ctx| scroll.paint(ctx, Rect::new(0, 0, 160, 40)).is_ok());

    let quiz = QuestionnaireForm::new(WidgetId(29), "Quiz", vec!["Q1".into()]);
    paint_on_all_surfaces(|ctx| quiz.paint(ctx, Rect::new(0, 0, 160, 32)).is_ok());

    let trace = TracePanel::new(WidgetId(30), "span");
    paint_on_all_surfaces(|ctx| trace.paint(ctx, Rect::new(0, 0, 160, 24)).is_ok());
}

#[test]
fn kit_widgets_sanitize_hostile_labels() {
    let badge = StatusBadge::new(WidgetId(40), "ok\u{202E}x", BadgeTone::Warn);
    assert!(!badge.label().contains('\u{202E}'));
}
