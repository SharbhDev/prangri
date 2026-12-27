pub fn sanitize_a11y_label(raw: &str) -> String {
    raw.to_owned()
}

#[test]
fn strips_bidi_and_control_chars() {
    assert_eq!(sanitize_a11y_label("Save\nFile"), "SaveFile");
    assert_eq!(sanitize_a11y_label("ok\u{202E}txt\u{2066}!"), "oktxt!");
    assert_eq!(sanitize_a11y_label("dir\u{061C}\u{200E}name"), "dirname");
}
