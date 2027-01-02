//! Kit showcase scenes for shadcn catalog parity (`ADR-0020`).

use std::collections::BTreeSet;

use super::{
    ShowcaseSceneResult,
    harness::{SceneFrame, SceneSpec, finish_scene},
};
use pn_core::{AriaMirrorBuilder, Rect, SrxDisplayList, WidgetId};
use pn_sbc::SbcThemeId;
use pn_widgets::{
    AlertDialog, AppSidebar, AspectRatioBox, AttachmentCard, BadgeTone, CalendarDate,
    CarouselPager, ChatBubble, ChatMarker, ChatMessage, CodeBlockPane, ContentCard,
    DatePickerField, DirectionScope, DropdownMenu, FieldLabel, FormField, HitMap, HoverCard,
    InputGroup, KbdChord, ListItemRow, MenuBar, MessageScroller, NativeSelect, NavigationMenu,
    OverlayPopover, PaintContext, QuestionnaireForm, RenderContext, SeparatorRule,
    SpinnerIndicator, StatusBadge, SurfaceProfile, TextDirection, TracePanel, TypeBlock, TypeRole,
};

fn kit_frame() -> (
    RenderContext,
    SrxDisplayList,
    String,
    Vec<(u64, String)>,
    HitMap,
    AriaMirrorBuilder,
) {
    (
        RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 100),
        SrxDisplayList::new(),
        String::new(),
        Vec::new(),
        HitMap::new(),
        AriaMirrorBuilder::new(),
    )
}

pub(super) fn scene_desktop_kit_batch1(
    capture_ppm: bool,
    seen: &mut BTreeSet<&'static str>,
) -> Result<ShowcaseSceneResult, String> {
    let badge = StatusBadge::new(WidgetId(19001), "Ready", BadgeTone::Pass);
    let label = FieldLabel::new(WidgetId(19002), "Name");
    let field = FormField::new(WidgetId(19003), "Email", "a@b.c");
    let group = InputGroup::new(WidgetId(19004), "$", "9", ".00");
    let select = NativeSelect::new(WidgetId(19005), "OS", vec!["macOS".into()]);
    let (render, mut list, mut glyph_buf, mut shaped, mut hit_map, mut aria) = kit_frame();
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        badge
            .paint(&mut ctx, Rect::new(4, 4, 100, 28))
            .map_err(|e| e.to_string())?;
        label
            .paint(&mut ctx, Rect::new(108, 4, 100, 28))
            .map_err(|e| e.to_string())?;
        field
            .paint(&mut ctx, Rect::new(4, 36, 312, 28))
            .map_err(|e| e.to_string())?;
        group
            .paint(&mut ctx, Rect::new(4, 68, 200, 28))
            .map_err(|e| e.to_string())?;
        select
            .paint(&mut ctx, Rect::new(208, 68, 108, 28))
            .map_err(|e| e.to_string())?;
        ctx.finalize().map_err(|e| e.to_string())?;
    }
    finish_scene(
        SceneSpec {
            id: "desktop-kit-batch1",
            expect_zero_band2: true,
            expect_sealed: false,
            expect_zero_shadows: false,
            capture_ppm,
            covered: &[
                "controls.status_badge",
                "controls.field_label",
                "controls.form_field",
                "controls.input_group",
                "controls.native_select",
            ],
        },
        SceneFrame {
            render: &render,
            list: &list,
            glyph_buf,
            hit_map: &hit_map,
            aria,
        },
        seen,
    )
}

pub(super) fn scene_desktop_kit_batch2(
    capture_ppm: bool,
    seen: &mut BTreeSet<&'static str>,
) -> Result<ShowcaseSceneResult, String> {
    let spinner = SpinnerIndicator::new(WidgetId(19006), "Load");
    let kbd = KbdChord::new(WidgetId(19007), "Cmd+K");
    let sep = SeparatorRule::new(WidgetId(19008), "Rule", false);
    let aspect = AspectRatioBox::new(WidgetId(19009), "Hero", 16, 9);
    let ty = TypeBlock::new(WidgetId(19010), "Title", TypeRole::Heading);
    let dir = DirectionScope::new(WidgetId(19011), "Copy", TextDirection::Ltr);
    let (render, mut list, mut glyph_buf, mut shaped, mut hit_map, mut aria) = kit_frame();
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        spinner
            .paint(&mut ctx, Rect::new(4, 4, 100, 28))
            .map_err(|e| e.to_string())?;
        kbd.paint(&mut ctx, Rect::new(108, 4, 100, 28))
            .map_err(|e| e.to_string())?;
        sep.paint(&mut ctx, Rect::new(212, 4, 104, 28))
            .map_err(|e| e.to_string())?;
        aspect
            .paint(&mut ctx, Rect::new(4, 36, 152, 64))
            .map_err(|e| e.to_string())?;
        ty.paint(&mut ctx, Rect::new(160, 36, 156, 28))
            .map_err(|e| e.to_string())?;
        dir.paint(&mut ctx, Rect::new(160, 68, 156, 32))
            .map_err(|e| e.to_string())?;
        ctx.finalize().map_err(|e| e.to_string())?;
    }
    finish_scene(
        SceneSpec {
            id: "desktop-kit-batch2",
            expect_zero_band2: true,
            expect_sealed: false,
            expect_zero_shadows: false,
            capture_ppm,
            covered: &[
                "controls.spinner",
                "controls.kbd_chord",
                "controls.separator_rule",
                "controls.aspect_ratio_box",
                "controls.type_block",
                "controls.direction_scope",
            ],
        },
        SceneFrame {
            render: &render,
            list: &list,
            glyph_buf,
            hit_map: &hit_map,
            aria,
        },
        seen,
    )
}

pub(super) fn scene_desktop_kit_batch3(
    capture_ppm: bool,
    seen: &mut BTreeSet<&'static str>,
) -> Result<ShowcaseSceneResult, String> {
    let card = ContentCard::new(WidgetId(19012), "Card", "Body");
    let alert = AlertDialog::new(WidgetId(19013), "Delete", "Remove file.", true);
    let drop = DropdownMenu::new(WidgetId(19014), "More", vec!["A".into()], true);
    let hover = HoverCard::new(WidgetId(19015), "User", "Profile", true);
    let pop = OverlayPopover::new(WidgetId(19016), "Help", "Hint", true);
    let (render, mut list, mut glyph_buf, mut shaped, mut hit_map, mut aria) = kit_frame();
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        card.paint(&mut ctx, Rect::new(4, 4, 152, 40))
            .map_err(|e| e.to_string())?;
        alert
            .paint(&mut ctx, Rect::new(160, 4, 156, 40))
            .map_err(|e| e.to_string())?;
        drop.paint(&mut ctx, Rect::new(4, 48, 152, 28))
            .map_err(|e| e.to_string())?;
        hover
            .paint(&mut ctx, Rect::new(160, 48, 156, 28))
            .map_err(|e| e.to_string())?;
        pop.paint(&mut ctx, Rect::new(4, 80, 312, 40))
            .map_err(|e| e.to_string())?;
        ctx.finalize().map_err(|e| e.to_string())?;
    }
    finish_scene(
        SceneSpec {
            id: "desktop-kit-batch3",
            expect_zero_band2: true,
            expect_sealed: false,
            expect_zero_shadows: false,
            capture_ppm,
            covered: &[
                "composites.content_card",
                "composites.alert_dialog",
                "composites.dropdown_menu",
                "composites.hover_card",
                "composites.overlay_popover",
            ],
        },
        SceneFrame {
            render: &render,
            list: &list,
            glyph_buf,
            hit_map: &hit_map,
            aria,
        },
        seen,
    )
}

pub(super) fn scene_desktop_kit_batch4(
    capture_ppm: bool,
    seen: &mut BTreeSet<&'static str>,
) -> Result<ShowcaseSceneResult, String> {
    let bar = MenuBar::new(WidgetId(19017), "File", vec!["New".into()], true);
    let nav = NavigationMenu::new(WidgetId(19018), "Docs", vec!["API".into()], true);
    let side = AppSidebar::new(WidgetId(19019), "App", vec!["Home".into()]);
    let car = CarouselPager::new(WidgetId(19020), "Slides", vec!["One".into()]);
    let date = DatePickerField::new(WidgetId(19021), "Due", CalendarDate::new(2026, 12, 31));
    let item = ListItemRow::new(WidgetId(19022), "Inbox", "3");
    let (render, mut list, mut glyph_buf, mut shaped, mut hit_map, mut aria) = kit_frame();
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        bar.paint(&mut ctx, Rect::new(4, 4, 152, 28))
            .map_err(|e| e.to_string())?;
        nav.paint(&mut ctx, Rect::new(160, 4, 156, 28))
            .map_err(|e| e.to_string())?;
        side.paint(&mut ctx, Rect::new(4, 36, 152, 40))
            .map_err(|e| e.to_string())?;
        car.paint(&mut ctx, Rect::new(160, 36, 156, 40))
            .map_err(|e| e.to_string())?;
        date.paint(&mut ctx, Rect::new(4, 80, 152, 28))
            .map_err(|e| e.to_string())?;
        item.paint(&mut ctx, Rect::new(160, 80, 156, 28))
            .map_err(|e| e.to_string())?;
        ctx.finalize().map_err(|e| e.to_string())?;
    }
    finish_scene(
        SceneSpec {
            id: "desktop-kit-batch4",
            expect_zero_band2: true,
            expect_sealed: false,
            expect_zero_shadows: false,
            capture_ppm,
            covered: &[
                "composites.menu_bar",
                "composites.navigation_menu",
                "composites.app_sidebar",
                "composites.carousel_pager",
                "composites.date_picker",
                "composites.list_item",
            ],
        },
        SceneFrame {
            render: &render,
            list: &list,
            glyph_buf,
            hit_map: &hit_map,
            aria,
        },
        seen,
    )
}

pub(super) fn scene_desktop_kit_batch5(
    capture_ppm: bool,
    seen: &mut BTreeSet<&'static str>,
) -> Result<ShowcaseSceneResult, String> {
    let code = CodeBlockPane::new(WidgetId(19023), "let x = 1;");
    let msg = ChatMessage::new(WidgetId(19024), "Hello");
    let bubble = ChatBubble::new(WidgetId(19025), "Hi");
    let attach = AttachmentCard::new(WidgetId(19026), "notes.txt");
    let marker = ChatMarker::new(WidgetId(19027), "Today");
    let scroll = MessageScroller::new(WidgetId(19028), "Chat", vec!["A".into()]);
    let quiz = QuestionnaireForm::new(WidgetId(19029), "Quiz", vec!["Q1".into()]);
    let trace = TracePanel::new(WidgetId(19030), "span");
    let (render, mut list, mut glyph_buf, mut shaped, mut hit_map, mut aria) = kit_frame();
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        code.paint(&mut ctx, Rect::new(4, 4, 152, 28))
            .map_err(|e| e.to_string())?;
        msg.paint(&mut ctx, Rect::new(160, 4, 156, 28))
            .map_err(|e| e.to_string())?;
        bubble
            .paint(&mut ctx, Rect::new(4, 36, 152, 28))
            .map_err(|e| e.to_string())?;
        attach
            .paint(&mut ctx, Rect::new(160, 36, 156, 28))
            .map_err(|e| e.to_string())?;
        marker
            .paint(&mut ctx, Rect::new(4, 68, 100, 28))
            .map_err(|e| e.to_string())?;
        scroll
            .paint(&mut ctx, Rect::new(108, 68, 100, 28))
            .map_err(|e| e.to_string())?;
        quiz.paint(&mut ctx, Rect::new(212, 68, 104, 28))
            .map_err(|e| e.to_string())?;
        trace
            .paint(&mut ctx, Rect::new(4, 100, 312, 28))
            .map_err(|e| e.to_string())?;
        ctx.finalize().map_err(|e| e.to_string())?;
    }
    finish_scene(
        SceneSpec {
            id: "desktop-kit-batch5",
            expect_zero_band2: true,
            expect_sealed: false,
            expect_zero_shadows: false,
            capture_ppm,
            covered: &[
                "composites.code_block",
                "composites.chat_message",
                "composites.chat_bubble",
                "composites.attachment_card",
                "composites.chat_marker",
                "composites.message_scroller",
                "composites.questionnaire",
                "composites.trace_panel",
            ],
        },
        SceneFrame {
            render: &render,
            list: &list,
            glyph_buf,
            hit_map: &hit_map,
            aria,
        },
        seen,
    )
}
