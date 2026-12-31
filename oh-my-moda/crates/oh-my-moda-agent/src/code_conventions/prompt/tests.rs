use std::fs;
use std::process::Command;

use super::{detect_project, sampled_source_files, system_prompt_segment_for_dir};
use crate::code_conventions::{IndentationStyle, NamingConvention};

fn write_git_repo_with_files(root: &std::path::Path, files: &[(&str, &str)]) {
    fs::create_dir_all(root).ok();
    let _ = Command::new("git")
        .arg("init")
        .current_dir(root)
        .status();
    let _ = Command::new("git")
        .arg("config")
        .arg("user.email")
        .arg("t@t.local")
        .current_dir(root)
        .status();
    let _ = Command::new("git")
        .arg("config")
        .arg("user.name")
        .arg("tests")
        .current_dir(root)
        .status();
    for (name, content) in files {
        let path = root.join(name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).ok();
        }
        fs::write(path, content).ok();
    }
    let _ = Command::new("git")
        .arg("add")
        .arg("-A")
        .current_dir(root)
        .status();
}

#[test]
fn segment_contains_detected_conventions_and_fixed_instructions() {
    let dir = tempfile::tempdir().expect("temp dir");
    write_git_repo_with_files(
        dir.path(),
        &[
            (
                "src/app.rs",
                "fn add(a: i32, b: i32) -> i32 {\n  return a + b;\n}\n",
            ),
            (
                "src/util.rs",
                "fn add_numbers(a: i32, b: i32) -> i32 {\n  return a + b;\n}\n",
            ),
        ],
    );
    let segment = system_prompt_segment_for_dir(dir.path()).expect("segment should exist");
    assert!(segment.contains("2 spaces"), "segment: {segment}");
    assert!(segment.contains("snake_case"), "segment: {segment}");
    assert!(
        segment.contains("Do not automatically reformat"),
        "segment: {segment}"
    );
    assert!(
        segment.contains("follow the style of the surrounding code"),
        "segment: {segment}"
    );
}

#[test]
fn segment_follows_surrounding_style_when_conventions_unclear() {
    let dir = tempfile::tempdir().expect("temp dir");
    let _ = Command::new("git").arg("init").current_dir(dir.path()).status();
    let segment = system_prompt_segment_for_dir(dir.path()).expect("segment should exist");
    assert_eq!(
        detect_project(dir.path()).indentation,
        IndentationStyle::Unknown
    );
    assert_eq!(detect_project(dir.path()).naming, NamingConvention::Unknown);
    assert!(segment.contains("unclear"), "segment: {segment}");
    assert!(
        segment.contains("follow the style of the surrounding code"),
        "segment: {segment}"
    );
    assert!(!segment.contains("ask the user"), "segment: {segment}");
}

#[test]
fn code_conventions_detect_project_aggregates_two_space_snake_case() {
    let dir = tempfile::tempdir().expect("temp dir");
    write_git_repo_with_files(
        dir.path(),
        &[
            ("src/lib.rs", "pub fn compute_total_price(items: &[i32]) -> i32 {\n    items.iter().sum()\n}\n"),
        ],
    );
    let cc = detect_project(dir.path());
    assert_eq!(cc.indentation, IndentationStyle::Spaces(4));
    assert_eq!(cc.naming, NamingConvention::SnakeCase);
    assert_eq!(cc.indent_width(), Some(4));
}

#[test]
fn sampled_source_files_respects_limit() {
    let dir = tempfile::tempdir().expect("temp dir");
    let files: Vec<_> = (0..30)
        .map(|i| (format!("file_{i}.rs"), "fn foo() {}\n"))
        .collect();
    let files: Vec<(&str, &str)> = files.iter().map(|(n, c)| (n.as_str(), *c)).collect();
    write_git_repo_with_files(dir.path(), &files);
    let sampled = sampled_source_files(dir.path(), 20);
    assert_eq!(sampled.len(), 20);
    for path in &sampled {
        assert!(path.starts_with(dir.path()));
    }
}


fn detected_line(files: &[(&str, &str)]) -> String {
    let dir = tempfile::tempdir().expect("temp dir");
    write_git_repo_with_files(dir.path(), files);
    let segment = system_prompt_segment_for_dir(dir.path()).expect("segment should exist");
    segment
        .lines()
        .find(|line| line.starts_with("Detected project conventions"))
        .expect("detected line")
        .to_string()
}

#[test]
fn segment_reports_js_and_python_snake_case() {
    let js = ("src/app.js", "function add_numbers(a, b) {\n  return a + b;\n}\n");
    let py = ("src/main.py", "def load_config(path):\n  return path\n");
    for files in [&[js][..], &[py][..], &[js, py][..]] {
        let line = detected_line(files);
        assert!(line.ends_with("indent = 2 spaces, naming = snake_case"), "{line}");
    }
}

#[test]
fn segment_reports_js_camel_case() {
    let line = detected_line(&[(
        "src/app.js",
        "function addNumbers(a, b) {\n    return a + b;\n}\n",
    )]);
    assert!(line.ends_with("indent = 4 spaces, naming = camelCase"), "{line}");
}

#[test]
fn segment_ignores_files_without_evidence() {
    let line = detected_line(&[
        ("a.js", "const a = 1;\n"),
        ("b.js", "const b = 1;\n"),
        ("c.js", "function add_numbers(a) {\n  return a;\n}\n"),
    ]);
    assert!(line.ends_with("indent = 2 spaces, naming = snake_case"), "{line}");
}

#[test]
fn segment_is_unclear_when_files_disagree() {
    let line = detected_line(&[
        ("a.js", "function add_numbers(a) {\n  return a;\n}\n"),
        ("b.js", "function addNumbers(a) {\n    return a;\n}\n"),
    ]);
    assert!(line.ends_with("indent = unclear, naming = unclear"), "{line}");
}
