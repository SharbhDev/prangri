//! Kit catalog widgets across six surfaces.

use super::*;

#[test]
fn host_mounts_kit_widgets_across_six_surfaces() -> Result<(), KitError> {
    let mut host = PnKitHost::new()?;
    let specs = six_surface_compact_test_specs();
    let catalog_ids = [
        "controls.status_badge",
        "controls.field_label",
        "controls.form_field",
        "controls.input_group",
        "controls.native_select",
        "controls.spinner",
        "controls.kbd_chord",
        "controls.separator_rule",
        "controls.aspect_ratio_box",
        "controls.type_block",
        "controls.direction_scope",
        "composites.content_card",
        "composites.alert_dialog",
        "composites.dropdown_menu",
        "composites.hover_card",
        "composites.overlay_popover",
        "composites.menu_bar",
        "composites.navigation_menu",
        "composites.app_sidebar",
        "composites.carousel_pager",
        "composites.date_picker",
        "composites.list_item",
        "composites.code_block",
        "composites.chat_message",
        "composites.chat_bubble",
        "composites.attachment_card",
        "composites.chat_marker",
        "composites.message_scroller",
        "composites.questionnaire",
        "composites.trace_panel",
    ];

    for (kind, w, h) in specs {
        let handle = host.create_surface(kind, w, h)?;
        for id in catalog_ids {
            assert!(host.catalog_spec(id).is_some(), "missing catalog id {id}");
            let _ = host.mount_catalog_widget(handle, id)?;
        }
        assert_eq!(host.widgets_on_surface(handle)?.len(), catalog_ids.len());
        host.destroy_surface(handle)?;
    }
    assert_eq!(host.live_widget_count(), 0);
    Ok(())
}
