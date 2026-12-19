use super::*;

#[test]
fn detect_indentation_two_spaces() {
    let content = "def add(a, b):\n  return a + b\n\nresult = add(1, 2)\n";
    assert_eq!(detect_indentation(content), IndentationStyle::Spaces(2));
}

#[test]
fn detect_indentation_four_spaces() {
    let content = "    fn foo() {\n        bar();\n    }\n";
    assert_eq!(detect_indentation(content), IndentationStyle::Spaces(4));
}

#[test]
fn detect_indentation_tabs() {
    let content = "\tfn foo() {\n\t\tbar();\n}\n";
    assert_eq!(detect_indentation(content), IndentationStyle::Tabs);
}

#[test]
fn detect_indentation_no_indent_is_unknown() {
    let content = "fn foo() {\nbar();\n}\n";
    assert_eq!(detect_indentation(content), IndentationStyle::Unknown);
}

#[test]
fn detect_indentation_empty_is_unknown() {
    assert_eq!(detect_indentation(""), IndentationStyle::Unknown);
    assert_eq!(detect_indentation("\n\n"), IndentationStyle::Unknown);
}

#[test]
fn detect_function_naming_snake_case() {
    let content = "fn add_numbers(a: i32, b: i32) -> i32 {\n    a + b\n}\n\nfn multiply(x: i32, y: i32) -> i32 {\n    x * y\n}\n";
    assert_eq!(
        detect_function_naming(content),
        NamingConvention::SnakeCase
    );
}

#[test]
fn detect_function_naming_pascal_case() {
    let content = "fn AddNumbers(a: i32, b: i32) -> i32 { a + b }\n";
    assert_eq!(detect_function_naming(content), NamingConvention::PascalCase);
}

#[test]
fn detect_function_naming_camel_case() {
    let content = "fn addNumbers(a: i32, b: i32) -> i32 { a + b }\n";
    assert_eq!(detect_function_naming(content), NamingConvention::CamelCase);
}

#[test]
fn detect_function_naming_no_function_is_unknown() {
    let content = "let x = 1;\nlet y = 2;\n";
    assert_eq!(detect_function_naming(content), NamingConvention::Unknown);
}

#[test]
fn code_conventions_describe_contains_detected_values() {
    let content = "def add(a, b):\n  return a + b\n\nfn add_numbers(a, b):\n  return a + b\n";
    let cc = CodeConventions::detect(content);
    let desc = cc.describe();
    assert!(desc.contains("2 空格"), "desc should contain 2-space indent: {desc}");
    assert!(desc.contains("snake_case"), "desc should contain snake_case: {desc}");
    assert_eq!(cc.indent_width(), Some(2));
}

#[test]
fn code_conventions_detect_bundles_indentation_and_naming() {
    let content = "  fn compute_total(items: &[i32]) -> i32 {\n    items.iter().sum()\n  }\n";
    let cc = CodeConventions::detect(content);
    assert_eq!(cc.indentation, IndentationStyle::Spaces(2));
    assert_eq!(cc.naming, NamingConvention::SnakeCase);
}
