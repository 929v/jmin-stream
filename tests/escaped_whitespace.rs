use jmin_core::minify_bytes;

#[test]
fn keeps_spaces_after_escaped_backslash() {
    let input = br#"{"k":"a\\ b"}"#;
    let output = minify_bytes(input).expect("minify");
    assert_eq!(String::from_utf8(output).unwrap(), r#"{"k":"a\\ b"}"#);
}
