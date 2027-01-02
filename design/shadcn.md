# shadcn Catalog Map

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2027-01-01
* **References:** [ADR-0020](../adr/0020-shadcn-kit-parity.md) | [Component Architecture](./component-architecture.md) | [Six-Surface Matrix](../features/matrix.md)

This map binds each public shadcn/ui component name to one Prangri catalog ID. Prangri implements the job in clean-room Rust. It does not copy React source.

## Surfaces

Each catalog ID paints on Desktop, Web canvas, Web ARIA, Mobile and tablet, TV, and SBC. `pn-kit` mounts the ID on those hosts. `pn-web` emits zero-JS HTML for the website surface.

## Existing Widgets

| shadcn name | Catalog ID | Prangri type |
| :--- | :--- | :--- |
| Accordion | `composites.accordion_group` | `AccordionGroup` |
| Alert | `composites.alert_banner` | `AlertBanner` |
| Avatar | `controls.avatar_badge` | `AvatarBadge` |
| Breadcrumb | `controls.breadcrumb_trail` | `BreadcrumbTrail` |
| Button | `controls.button_bar` | `ButtonBar` |
| Button Group | `controls.action_list` | `ActionList` |
| Calendar | `controls.calendar_grid` | `CalendarGrid` |
| Chart | `composites.metric_bar_chart` | `MetricBarChart` |
| Checkbox | `controls.toggle` | `ToggleControl` |
| Collapsible | `controls.collapsible_section` | `CollapsibleSection` |
| Combobox | `controls.combobox` | `Combobox` |
| Command | `composites.command_palette` | `CommandPaletteWidget` |
| Context Menu | `composites.context_menu` | `ContextMenu` |
| Data Table | `composites.data_table` | `DataTable` |
| Dialog | `composites.dialog_sheet` | `DialogSheet` |
| Drawer | `composites.drawer_sheet` | `DrawerSheet` |
| Empty | `composites.empty_state_card` | `EmptyStateCard` |
| Input | `controls.text_field` | `TextField` |
| Input OTP | `controls.pin_code_input` | `PinCodeInput` |
| Pagination | `controls.pagination_bar` | `PaginationBar` |
| Progress | `controls.progress_meter` | `ProgressMeter` |
| Radio Group | `controls.radio_group` | `RadioGroup` |
| Resizable | `controls.split_divider` | `SplitDivider` |
| Scroll Area | `primitives.viewport` | `VirtualViewport` |
| Select | `controls.select` | `SelectControl` |
| Sheet | `composites.drawer_sheet` | `DrawerSheet` |
| Skeleton | `controls.skeleton_placeholder` | `SkeletonPlaceholder` |
| Slider | `controls.range_slider` | `RangeSlider` |
| Switch | `controls.toggle` | `ToggleControl` |
| Table | `composites.data_table` | `DataTable` |
| Tabs | `composites.tab_panel` | `TabPanelContainer` |
| Textarea | `controls.text_area` | `TextArea` |
| Toast | `composites.status_toast_bar` | `StatusToastBar` |
| Sonner | `composites.status_toast_bar` | `StatusToastBar` |
| Toggle | `controls.toggle` | `ToggleControl` |
| Toggle Group | `controls.segmented_control` | `SegmentedControl` |
| Tooltip | `composites.tooltip_popover` | `TooltipPopover` |

## Kit Widgets

| shadcn name | Catalog ID | Prangri type |
| :--- | :--- | :--- |
| Alert Dialog | `composites.alert_dialog` | `AlertDialog` |
| Aspect Ratio | `controls.aspect_ratio_box` | `AspectRatioBox` |
| Attachment | `composites.attachment_card` | `AttachmentCard` |
| Badge | `controls.status_badge` | `StatusBadge` |
| Bubble | `composites.chat_bubble` | `ChatBubble` |
| Card | `composites.content_card` | `ContentCard` |
| Carousel | `composites.carousel_pager` | `CarouselPager` |
| Code Block | `composites.code_block` | `CodeBlockPane` |
| Date Picker | `composites.date_picker` | `DatePickerField` |
| Direction | `controls.direction_scope` | `DirectionScope` |
| Dropdown Menu | `composites.dropdown_menu` | `DropdownMenu` |
| Field | `controls.form_field` | `FormField` |
| Form | `controls.form_field` | `FormField` |
| Hover Card | `composites.hover_card` | `HoverCard` |
| Input Group | `controls.input_group` | `InputGroup` |
| Item | `composites.list_item` | `ListItemRow` |
| Kbd | `controls.kbd_chord` | `KbdChord` |
| Label | `controls.field_label` | `FieldLabel` |
| Marker | `composites.chat_marker` | `ChatMarker` |
| Menubar | `composites.menu_bar` | `MenuBar` |
| Message | `composites.chat_message` | `ChatMessage` |
| Message Scroller | `composites.message_scroller` | `MessageScroller` |
| Native Select | `controls.native_select` | `NativeSelect` |
| Navigation Menu | `composites.navigation_menu` | `NavigationMenu` |
| Popover | `composites.overlay_popover` | `OverlayPopover` |
| Questionnaire | `composites.questionnaire` | `QuestionnaireForm` |
| Separator | `controls.separator_rule` | `SeparatorRule` |
| Sidebar | `composites.app_sidebar` | `AppSidebar` |
| Spinner | `controls.spinner` | `SpinnerIndicator` |
| Trace | `composites.trace_panel` | `TracePanel` |
| Typography | `controls.type_block` | `TypeBlock` |
