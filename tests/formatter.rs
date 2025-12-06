use see_el_eye::output::OutputFormatter;
use serde_json::json;

#[test]
fn test_format_json_compact() {
    let formatter = OutputFormatter::Json;
    let data = json!({"name": "test", "value": 42});
    let result = formatter.format(&data).unwrap();
    assert_eq!(result, r#"{"name":"test","value":42}"#);
}

#[test]
fn test_format_pretty() {
    let formatter = OutputFormatter::Pretty;
    let data = json!({"name": "test", "value": 42});
    let result = formatter.format(&data).unwrap();
    // Pretty format should include newlines and indentation
    assert!(result.contains("name"));
    assert!(result.contains("test"));
    assert!(result.contains("value"));
    assert!(result.contains("42"));
    assert!(result.contains('\n'));
}

#[test]
fn test_format_nested_json() {
    let formatter = OutputFormatter::Json;
    let data = json!({
        "project": {
            "name": "test",
            "ecosystems": ["rust", "nodejs"]
        }
    });
    let result = formatter.format(&data).unwrap();
    assert!(result.contains("project"));
    assert!(result.contains("rust"));
}

#[test]
fn test_format_string_json() {
    let formatter = OutputFormatter::Json;
    let result = formatter.format_string("hello world");
    assert_eq!(result, r#""hello world""#);
}

#[test]
fn test_format_string_pretty() {
    let formatter = OutputFormatter::Pretty;
    let result = formatter.format_string("hello world");
    assert_eq!(result, "hello world");
}

#[test]
fn test_formatter_from_str() {
    assert_eq!(
        "json".parse::<OutputFormatter>().unwrap(),
        OutputFormatter::Json
    );
    assert_eq!(
        "pretty".parse::<OutputFormatter>().unwrap(),
        OutputFormatter::Pretty
    );
    assert_eq!(
        "text".parse::<OutputFormatter>().unwrap(),
        OutputFormatter::Pretty
    );
}

#[test]
fn test_formatter_invalid() {
    let result = "invalid".parse::<OutputFormatter>();
    assert!(result.is_err());
}
