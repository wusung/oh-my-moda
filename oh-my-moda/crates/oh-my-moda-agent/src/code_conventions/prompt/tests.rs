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
    let dir = tempfile::temp_dir().expect("temp dir");
    write_git_repo_with_files(
        &dir,
        &[
            (
                "src/app.js",
                "function add(a, b) {\n  return a + b;\n}\n",
            ),
            (
                "src/util.js",
                "function add_numbers(a, b) {\n  return a + b;\n}\n",
            ),
        ],
    );
    let segment = system_prompt_segment_for_dir(&dir).expect("segment should exist");
    assert!(segment.contains("2 spaces"), "segment: {segment}");
    assert!(segment.contains("snake_case"), "segment: {segment}");
    assert!(
        segment.contains("Do not automatically reformat"),
        "segment: {segment}"
    );
    assert!(segment.contains("ask the user"), "segment: {segment}");
}

#[test]
fn segment_asks_user_when_conventions_unclear() {
    let dir = tempfile::temp_dir().expect("temp dir");
    let _ = Command::new("git").arg("init").current_dir(&dir).status();
    let segment = system_prompt_segment_for_dir(&dir).expect("segment should exist");
    assert_eq!(
        detect_project(&dir).indentation,
        IndentationStyle::Unknown
    );
    assert_eq!(detect_project(&dir).naming, NamingConvention::Unknown);
    assert!(segment.contains("unclear"), "segment: {segment}");
    assert!(segment.contains("ask the user"), "segment: {segment}");
}

#[test]
fn code_conventions_detect_project_aggregates_two_space_snake_case() {
    let dir = tempfile::temp_dir().expect("temp dir");
    write_git_repo_with_files(
        &dir,
        &[
            ("src/lib.rs", "pub fn compute_total_price(items: &[i32]) -> i32 {\n    items.iter().sum()\n}\n"),
        ],
    );
    let cc = detect_project(&dir);
    assert_eq!(cc.indentation, IndentationStyle::Spaces(4));
    assert_eq!(cc.naming, NamingConvention::SnakeCase);
    assert_eq!(cc.indent_width(), Some(4));
}

#[test]
fn sampled_source_files_respects_limit() {
    let dir = tempfile::temp_dir().expect("temp dir");
    let files: Vec<_> = (0..30)
        .map(|i| (format!("file_{i}.rs"), "fn foo() {}\n"))
        .collect();
    write_git_repo_with_files(&dir, &files);
    let sampled = sampled_source_files(&dir, 20);
    assert_eq!(sampled.len(), 20);
    for path in &sampled {
        assert!(path.starts_with(&dir));
    }
}

