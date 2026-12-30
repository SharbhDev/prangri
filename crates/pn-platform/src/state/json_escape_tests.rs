use super::escape_json_str;

#[test]
fn escapes_rfc8259_c0_control_characters() {
    assert_eq!(
        escape_json_str("a\x00b\x08c\x0cd\x1be\nf\rg\th\"\\"),
        r#"a\u0000b\bc\fd\u001be\nf\rg\th\"\\"#
    );
}
