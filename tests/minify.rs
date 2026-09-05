use jmin_core::{minify_bytes, minify_reader};
use std::io::Cursor;

#[test]
fn removes_whitespace_and_keeps_key_order() {
    let input = br#"{
        "z": 1,
        "a": [ true, null, "x y" ],
        "m": { "b": 2, "a": 3 }
    }"#;
    let output = minify_bytes(input).expect("minify");
    assert_eq!(
        String::from_utf8(output).unwrap(),
        r#"{"z":1,"a":[true,null,"x y"],"m":{"b":2,"a":3}}"#
    );
}

#[test]
fn preserves_escapes_inside_strings() {
    let input = br#" { "k" : "a\"b\\c" } "#;
    let output = minify_bytes(input).expect("minify");
    assert_eq!(String::from_utf8(output).unwrap(), r#"{"k":"a\"b\\c"}"#);
}

#[test]
fn reads_from_any_reader() {
    let mut reader = Cursor::new(br#" { "n" : 42 } "#.to_vec());
    let mut output = Vec::new();
    let written = minify_reader(&mut reader, &mut output).expect("minify");
    assert_eq!(written, 8);
    assert_eq!(String::from_utf8(output).unwrap(), r#"{"n":42}"#);
}

#[test]
fn rejects_unterminated_string() {
    let error = minify_bytes(br#"{"a":"x"#).expect_err("must fail");
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
}
