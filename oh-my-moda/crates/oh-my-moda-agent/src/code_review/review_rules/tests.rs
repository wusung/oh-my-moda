use super::*;

#[test]
fn changed_files_handles_spaces_quotes_renames_and_deletes() {
    let diff = concat!(
        "diff --git a/src/a/x.rs b/src/a/x.rs\n--- a/src/a/x.rs\n+++ b/src/a/x.rs\n@@ -1 +1 @@\n-foo\n+diff --git a/no b/no\n",
        "diff --git a/my docs/a b.md b/my docs/a b.md\nnew file mode 100644\n",
        "diff --git a/old/n.rs b/new dir/n.rs\nsimilarity index 100%\nrename from old/n.rs\nrename to new dir/n.rs\n",
        "diff --git \"a/\\346\\226\\207/z.rs\" \"b/\\346\\226\\207/z.rs\"\n",
        "diff --git a/gone.rs b/gone.rs\ndeleted file mode 100644\n--- a/gone.rs\n+++ /dev/null\n",
    );
    assert_eq!(changed_files(diff), ["gone.rs", "my docs/a b.md", "new dir/n.rs", "src/a/x.rs", "文/z.rs"]);
}

#[test]
fn folders_above_counts_files_and_rejects_escaping_paths() {
    let files = ["a/b/x.rs", "a/y.rs", "top.rs", "../out/z.rs", "/etc/z.rs"].map(String::from);
    let got: Vec<_> = folders_above(&files).into_iter().collect();
    assert_eq!(got, [("a".to_string(), 2), ("a/b".to_string(), 1)]);
}

#[test]
fn total_budget_lists_each_skipped_file() {
    let mut budget = MAX_FILE_BYTES + 10;
    let big = || Ok("x".repeat(MAX_FILE_BYTES));
    let files = vec![
        rule_file("a/REVIEW.md".into(), "folder".into(), 1, big(), &mut budget),
        rule_file("b/REVIEW.md".into(), "folder".into(), 1, big(), &mut budget),
        rule_file("c/REVIEW.md".into(), "folder".into(), 1, Ok("small".into()), &mut budget),
    ];
    let rules = ReviewRules { files, not_applicable: Vec::new() };
    let summary = rules.summary().unwrap();
    assert!(summary.contains("a/REVIEW.md (folder) — applied"), "{summary}");
    assert!(summary.contains("b/REVIEW.md (folder) — not applied: REVIEW.md files exceed"), "{summary}");
    assert!(summary.contains("c/REVIEW.md (folder) — applied"), "{summary}");
}

#[test]
fn truncation_respects_char_boundaries() {
    let mut budget = MAX_TOTAL_BYTES;
    let text = format!("x{}", "規".repeat(MAX_FILE_BYTES / 3));
    let file = rule_file(REVIEW_MD.into(), "root".into(), 1, Ok(text), &mut budget);
    assert_eq!(file.status, Status::Truncated);
    assert_eq!(file.text.len(), MAX_FILE_BYTES - 2);
}
