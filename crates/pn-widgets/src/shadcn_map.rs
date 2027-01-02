//! Clean-room map from public shadcn/ui names to Prangri catalog IDs (`ADR-0020`).

/// One public shadcn component name bound to a Prangri catalog ID.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShadcnParityEntry {
    /// Public shadcn/ui component name.
    pub shadcn_name: &'static str,
    /// Canonical `WIDGET_CATALOG` identifier.
    pub catalog_id: &'static str,
}

/// Canonical clean-room map for every public shadcn job plus `Form` and `Sonner`.
pub const SHADCN_PARITY_MAP: &[ShadcnParityEntry] = &[
    ShadcnParityEntry {
        shadcn_name: "Accordion",
        catalog_id: "composites.accordion_group",
    },
    ShadcnParityEntry {
        shadcn_name: "Alert",
        catalog_id: "composites.alert_banner",
    },
    ShadcnParityEntry {
        shadcn_name: "Alert Dialog",
        catalog_id: "composites.alert_dialog",
    },
    ShadcnParityEntry {
        shadcn_name: "Aspect Ratio",
        catalog_id: "controls.aspect_ratio_box",
    },
    ShadcnParityEntry {
        shadcn_name: "Attachment",
        catalog_id: "composites.attachment_card",
    },
    ShadcnParityEntry {
        shadcn_name: "Avatar",
        catalog_id: "controls.avatar_badge",
    },
    ShadcnParityEntry {
        shadcn_name: "Badge",
        catalog_id: "controls.status_badge",
    },
    ShadcnParityEntry {
        shadcn_name: "Breadcrumb",
        catalog_id: "controls.breadcrumb_trail",
    },
    ShadcnParityEntry {
        shadcn_name: "Bubble",
        catalog_id: "composites.chat_bubble",
    },
    ShadcnParityEntry {
        shadcn_name: "Button",
        catalog_id: "controls.button_bar",
    },
    ShadcnParityEntry {
        shadcn_name: "Button Group",
        catalog_id: "controls.action_list",
    },
    ShadcnParityEntry {
        shadcn_name: "Calendar",
        catalog_id: "controls.calendar_grid",
    },
    ShadcnParityEntry {
        shadcn_name: "Card",
        catalog_id: "composites.content_card",
    },
    ShadcnParityEntry {
        shadcn_name: "Carousel",
        catalog_id: "composites.carousel_pager",
    },
    ShadcnParityEntry {
        shadcn_name: "Chart",
        catalog_id: "composites.metric_bar_chart",
    },
    ShadcnParityEntry {
        shadcn_name: "Checkbox",
        catalog_id: "controls.toggle",
    },
    ShadcnParityEntry {
        shadcn_name: "Code Block",
        catalog_id: "composites.code_block",
    },
    ShadcnParityEntry {
        shadcn_name: "Collapsible",
        catalog_id: "controls.collapsible_section",
    },
    ShadcnParityEntry {
        shadcn_name: "Combobox",
        catalog_id: "controls.combobox",
    },
    ShadcnParityEntry {
        shadcn_name: "Command",
        catalog_id: "composites.command_palette",
    },
    ShadcnParityEntry {
        shadcn_name: "Context Menu",
        catalog_id: "composites.context_menu",
    },
    ShadcnParityEntry {
        shadcn_name: "Data Table",
        catalog_id: "composites.data_table",
    },
    ShadcnParityEntry {
        shadcn_name: "Date Picker",
        catalog_id: "composites.date_picker",
    },
    ShadcnParityEntry {
        shadcn_name: "Dialog",
        catalog_id: "composites.dialog_sheet",
    },
    ShadcnParityEntry {
        shadcn_name: "Direction",
        catalog_id: "controls.direction_scope",
    },
    ShadcnParityEntry {
        shadcn_name: "Drawer",
        catalog_id: "composites.drawer_sheet",
    },
    ShadcnParityEntry {
        shadcn_name: "Dropdown Menu",
        catalog_id: "composites.dropdown_menu",
    },
    ShadcnParityEntry {
        shadcn_name: "Empty",
        catalog_id: "composites.empty_state_card",
    },
    ShadcnParityEntry {
        shadcn_name: "Field",
        catalog_id: "controls.form_field",
    },
    ShadcnParityEntry {
        shadcn_name: "Form",
        catalog_id: "controls.form_field",
    },
    ShadcnParityEntry {
        shadcn_name: "Hover Card",
        catalog_id: "composites.hover_card",
    },
    ShadcnParityEntry {
        shadcn_name: "Input",
        catalog_id: "controls.text_field",
    },
    ShadcnParityEntry {
        shadcn_name: "Input Group",
        catalog_id: "controls.input_group",
    },
    ShadcnParityEntry {
        shadcn_name: "Input OTP",
        catalog_id: "controls.pin_code_input",
    },
    ShadcnParityEntry {
        shadcn_name: "Item",
        catalog_id: "composites.list_item",
    },
    ShadcnParityEntry {
        shadcn_name: "Kbd",
        catalog_id: "controls.kbd_chord",
    },
    ShadcnParityEntry {
        shadcn_name: "Label",
        catalog_id: "controls.field_label",
    },
    ShadcnParityEntry {
        shadcn_name: "Marker",
        catalog_id: "composites.chat_marker",
    },
    ShadcnParityEntry {
        shadcn_name: "Menubar",
        catalog_id: "composites.menu_bar",
    },
    ShadcnParityEntry {
        shadcn_name: "Message",
        catalog_id: "composites.chat_message",
    },
    ShadcnParityEntry {
        shadcn_name: "Message Scroller",
        catalog_id: "composites.message_scroller",
    },
    ShadcnParityEntry {
        shadcn_name: "Native Select",
        catalog_id: "controls.native_select",
    },
    ShadcnParityEntry {
        shadcn_name: "Navigation Menu",
        catalog_id: "composites.navigation_menu",
    },
    ShadcnParityEntry {
        shadcn_name: "Pagination",
        catalog_id: "controls.pagination_bar",
    },
    ShadcnParityEntry {
        shadcn_name: "Popover",
        catalog_id: "composites.overlay_popover",
    },
    ShadcnParityEntry {
        shadcn_name: "Progress",
        catalog_id: "controls.progress_meter",
    },
    ShadcnParityEntry {
        shadcn_name: "Questionnaire",
        catalog_id: "composites.questionnaire",
    },
    ShadcnParityEntry {
        shadcn_name: "Radio Group",
        catalog_id: "controls.radio_group",
    },
    ShadcnParityEntry {
        shadcn_name: "Resizable",
        catalog_id: "controls.split_divider",
    },
    ShadcnParityEntry {
        shadcn_name: "Scroll Area",
        catalog_id: "primitives.viewport",
    },
    ShadcnParityEntry {
        shadcn_name: "Select",
        catalog_id: "controls.select",
    },
    ShadcnParityEntry {
        shadcn_name: "Separator",
        catalog_id: "controls.separator_rule",
    },
    ShadcnParityEntry {
        shadcn_name: "Sheet",
        catalog_id: "composites.drawer_sheet",
    },
    ShadcnParityEntry {
        shadcn_name: "Sidebar",
        catalog_id: "composites.app_sidebar",
    },
    ShadcnParityEntry {
        shadcn_name: "Skeleton",
        catalog_id: "controls.skeleton_placeholder",
    },
    ShadcnParityEntry {
        shadcn_name: "Slider",
        catalog_id: "controls.range_slider",
    },
    ShadcnParityEntry {
        shadcn_name: "Sonner",
        catalog_id: "composites.status_toast_bar",
    },
    ShadcnParityEntry {
        shadcn_name: "Spinner",
        catalog_id: "controls.spinner",
    },
    ShadcnParityEntry {
        shadcn_name: "Switch",
        catalog_id: "controls.toggle",
    },
    ShadcnParityEntry {
        shadcn_name: "Table",
        catalog_id: "composites.data_table",
    },
    ShadcnParityEntry {
        shadcn_name: "Tabs",
        catalog_id: "composites.tab_panel",
    },
    ShadcnParityEntry {
        shadcn_name: "Textarea",
        catalog_id: "controls.text_area",
    },
    ShadcnParityEntry {
        shadcn_name: "Toast",
        catalog_id: "composites.status_toast_bar",
    },
    ShadcnParityEntry {
        shadcn_name: "Toggle",
        catalog_id: "controls.toggle",
    },
    ShadcnParityEntry {
        shadcn_name: "Toggle Group",
        catalog_id: "controls.segmented_control",
    },
    ShadcnParityEntry {
        shadcn_name: "Tooltip",
        catalog_id: "composites.tooltip_popover",
    },
    ShadcnParityEntry {
        shadcn_name: "Trace",
        catalog_id: "composites.trace_panel",
    },
    ShadcnParityEntry {
        shadcn_name: "Typography",
        catalog_id: "controls.type_block",
    },
];

/// Looks up the catalog ID for one public shadcn name.
#[must_use]
pub fn catalog_id_for_shadcn(name: &str) -> Option<&'static str> {
    SHADCN_PARITY_MAP
        .iter()
        .find(|entry| entry.shadcn_name == name)
        .map(|entry| entry.catalog_id)
}
