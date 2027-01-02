//! Catalog entries for the clean-room shadcn kit (`ADR-0020`).

use super::*;

const fn kit_spec(
    id: &'static str,
    layer: &'static str,
    primary_role: A11yRole,
    tv_10ft: &'static str,
) -> WidgetSpec {
    WidgetSpec {
        id,
        layer,
        milestone: "KIT",
        shulni_tier: ShulniTier::Host,
        primary_role,
        desktop: "Full",
        web_canvas: "Full",
        web_aria: "DEG-WEB-ARIA",
        mobile_tablet: "DEG-MOB-SHEET",
        tv_10ft,
        sbc_512mib: "DEG-SBC-QUANT",
    }
}

pub(super) const KIT_WIDGETS: &[WidgetSpec] = &[
    kit_spec(
        "controls.status_badge",
        "controls",
        A11yRole::Status,
        "ReadOnly",
    ),
    kit_spec(
        "controls.field_label",
        "controls",
        A11yRole::Region,
        "ReadOnly",
    ),
    kit_spec(
        "controls.form_field",
        "controls",
        A11yRole::TextInput,
        "ReadOnly",
    ),
    kit_spec(
        "controls.input_group",
        "controls",
        A11yRole::TextInput,
        "ReadOnly",
    ),
    kit_spec(
        "controls.native_select",
        "controls",
        A11yRole::ListBox,
        "DEG-TV-DPAD",
    ),
    kit_spec("controls.spinner", "controls", A11yRole::Status, "ReadOnly"),
    kit_spec(
        "controls.kbd_chord",
        "controls",
        A11yRole::Region,
        "ReadOnly",
    ),
    kit_spec(
        "controls.separator_rule",
        "controls",
        A11yRole::Region,
        "ReadOnly",
    ),
    kit_spec(
        "controls.aspect_ratio_box",
        "controls",
        A11yRole::Region,
        "ReadOnly",
    ),
    kit_spec(
        "controls.type_block",
        "controls",
        A11yRole::Region,
        "ReadOnly",
    ),
    kit_spec(
        "controls.direction_scope",
        "controls",
        A11yRole::Button,
        "DEG-TV-DPAD",
    ),
    kit_spec(
        "composites.content_card",
        "composites",
        A11yRole::Region,
        "ReadOnly",
    ),
    kit_spec(
        "composites.alert_dialog",
        "composites",
        A11yRole::ModalDialog,
        "DEG-TV-DPAD",
    ),
    kit_spec(
        "composites.dropdown_menu",
        "composites",
        A11yRole::ListBox,
        "DEG-TV-DPAD",
    ),
    kit_spec(
        "composites.hover_card",
        "composites",
        A11yRole::Region,
        "ReadOnly",
    ),
    kit_spec(
        "composites.overlay_popover",
        "composites",
        A11yRole::Region,
        "DEG-TV-DPAD",
    ),
    kit_spec(
        "composites.menu_bar",
        "composites",
        A11yRole::ListBox,
        "DEG-TV-DPAD",
    ),
    kit_spec(
        "composites.navigation_menu",
        "composites",
        A11yRole::ListBox,
        "DEG-TV-DPAD",
    ),
    kit_spec(
        "composites.app_sidebar",
        "composites",
        A11yRole::Pane,
        "DEG-TV-DPAD",
    ),
    kit_spec(
        "composites.carousel_pager",
        "composites",
        A11yRole::Region,
        "DEG-TV-DPAD",
    ),
    kit_spec(
        "composites.date_picker",
        "composites",
        A11yRole::Button,
        "DEG-TV-DPAD",
    ),
    kit_spec(
        "composites.list_item",
        "composites",
        A11yRole::Option,
        "DEG-TV-DPAD",
    ),
    kit_spec(
        "composites.code_block",
        "composites",
        A11yRole::Region,
        "ReadOnly",
    ),
    kit_spec(
        "composites.chat_message",
        "composites",
        A11yRole::Region,
        "ReadOnly",
    ),
    kit_spec(
        "composites.chat_bubble",
        "composites",
        A11yRole::Region,
        "ReadOnly",
    ),
    kit_spec(
        "composites.attachment_card",
        "composites",
        A11yRole::Region,
        "ReadOnly",
    ),
    kit_spec(
        "composites.chat_marker",
        "composites",
        A11yRole::Status,
        "ReadOnly",
    ),
    kit_spec(
        "composites.message_scroller",
        "composites",
        A11yRole::Region,
        "DEG-TV-DPAD",
    ),
    kit_spec(
        "composites.questionnaire",
        "composites",
        A11yRole::Region,
        "DEG-TV-DPAD",
    ),
    kit_spec(
        "composites.trace_panel",
        "composites",
        A11yRole::Status,
        "ReadOnly",
    ),
];
