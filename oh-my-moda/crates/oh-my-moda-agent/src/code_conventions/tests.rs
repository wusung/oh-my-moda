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

#[test]
fn detect_indentation_uses_level_width_in_class_methods() {
    let two = "class Cart {\n  constructor(items) {\n    this.items = items;\n    this.total = 0;\n    this.count = 0;\n  }\n\n  add(item) {\n    this.items.push(item);\n    this.count += 1;\n    return this.total;\n  }\n}\n";
    assert_eq!(detect_indentation(two), IndentationStyle::Spaces(2));
    let four = two.replace("  ", "    ");
    assert_eq!(detect_indentation(&four), IndentationStyle::Spaces(4));
}

#[test]
fn detect_indentation_ignores_block_comment_alignment() {
    let content = "/**\n * Adds.\n */\nfunction addAll(a) {\n  /**\n   * Inner.\n   */\n  return a;\n}\n";
    assert_eq!(detect_indentation(content), IndentationStyle::Spaces(2));
}

#[test]
fn detect_indentation_conflict_is_unknown() {
    let content = "def a():\n  return 1\n\ndef b():\n    return 2\n";
    assert_eq!(detect_indentation(content), IndentationStyle::Unknown);
}

#[test]
fn detect_function_naming_js_function() {
    let snake = "function add_numbers(a, b) {\n  return a + b;\n}\nexport async function load_all() {}\n";
    assert_eq!(detect_function_naming(snake), NamingConvention::SnakeCase);
    let camel = "function addNumbers(a, b) {\n  return a + b;\n}\nexport default function* loadAll<T>(x: T) {}\n";
    assert_eq!(detect_function_naming(camel), NamingConvention::CamelCase);
}

#[test]
fn detect_function_naming_js_class_methods() {
    let content = "class Cart {\n  constructor(items) {\n    if (items) {\n      save_state(items);\n    }\n  }\n  private async addItem(\n    item: Item,\n  ): Promise<void> {\n  }\n  static fromJson(raw) {\n  }\n}\n";
    assert_eq!(detect_function_naming(content), NamingConvention::CamelCase);
}

#[test]
fn detect_function_naming_python_def() {
    let content = "class A:\n    def __init__(self):\n        pass\n\n    async def _load_file(self):\n        pass\n";
    assert_eq!(detect_function_naming(content), NamingConvention::SnakeCase);
}

#[test]
fn detect_function_naming_without_evidence_is_unknown() {
    // 單一單字兩種慣例都符合；元件名稱與註解內的字樣不是證據。
    let content = "// the function add_numbers(a) is gone\nfunction add(a) {}\nfunction AppShell() {}\n";
    assert_eq!(detect_function_naming(content), NamingConvention::Unknown);
}

#[test]
fn detect_function_naming_conflict_is_unknown() {
    let content = "function add_numbers() {}\nfunction addNumbers() {}\n";
    assert_eq!(detect_function_naming(content), NamingConvention::Unknown);
}
