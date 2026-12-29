use super::*;
use std::fs;

/// 檔名含 ESC 與 BEL 的略過檔：輸出不得含控制碼，可見部分仍要出現（對照）。
#[test]
fn skipped_name_with_escape_is_sanitized_but_visible_part_remains() {
    let root = tempfile::tempdir().unwrap();
    let repo = root.path().join("repo");
    let agents = repo.join(".claude/agents");
    fs::create_dir_all(repo.join(".git")).unwrap();
    fs::create_dir_all(&agents).unwrap();
    // 沒有 description → 略過並記入清單。
    let evil = "e\u{1b}]0;visible.md";
    fs::write(agents.join(evil), "---\nname: ev\n---\nx").unwrap();
    fs::write(agents.join("plain.md"), "---\nname: pl\n---\nx").unwrap();
    let out = lines_for(&AgentDirs {
        managed: None,
        home: None,
        cwd: repo.clone(),
        add_dirs: Vec::new(),
        include_project: true,
        include_user: true,
    });
    let text = out.join("\n");
    assert!(!text.contains('\u{1b}') && !text.contains('\u{7}'), "控制碼外洩：{text:?}");
    assert!(text.contains("visible.md"), "檔名可見部分應保留：{text}");
    assert!(text.contains("plain.md"), "對照：一般檔名照常顯示：{text}");
    assert!(text.contains("缺少 description"), "{text}");
}

#[test]
fn nothing_skipped_says_so() {
    let root = tempfile::tempdir().unwrap();
    let out = lines_for(&AgentDirs {
        managed: None,
        home: None,
        cwd: root.path().to_path_buf(),
        add_dirs: Vec::new(),
        include_project: true,
        include_user: true,
    });
    assert_eq!(out, vec!["- none skipped".to_string()]);
}
