use super::*;

/// 受保護的位置（git 的實際輸出）：說明指出在沙箱外執行，並明示 allowWrite 不開放；說明含該行的完整路徑。
#[test]
fn protected_positions_say_run_outside_with_the_full_path() {
    for (text, path) in [
        ("error: could not write config file .git/config: Device or resource busy", ".git/config"),
        ("fatal: could not create directory of '/w/.git/worktrees/x': Read-only file system", "/w/.git/worktrees/x"),
        ("error: could not write config file /w/.git/modules/a/b/config: Device or resource busy", "/w/.git/modules/a/b/config"),
    ] {
        let note = note(text).unwrap_or_else(|| panic!("{text}"));
        assert!(note.contains("在沙箱外執行") && note.contains("allowWrite 不會開放"), "{note}");
        assert!(note.contains(&format!("`{path}`")), "{note} 應含完整路徑 {path}");
    }
}

/// 整個 `.git` 唯讀（子目錄啟動）：說明指出 `.git` 路徑、根目錄與 allowWrite，且不含「在沙箱外執行」。
/// 位置判斷只看 `.git` 之下的位置：worktree 內的 `index.lock`、分支名稱為 `config` 的 refs、模組內的 index 都不是受保護位置。
#[test]
fn whole_git_dir_read_only_names_the_git_path() {
    for (text, git) in [
        ("fatal: Unable to create '/w/main/.git/worktrees/wt/index.lock': Read-only file system", "/w/main/.git"),
        ("fatal: Unable to create '/w/.git/refs/heads/config': Read-only file system", "/w/.git"),
        ("fatal: Unable to create '/w/.git/modules/a/index.lock': Read-only file system", "/w/.git"),
        ("fatal: Unable to create '/w/.git/index.lock': Read-only file system", "/w/.git"),
    ] {
        let note = note(text).unwrap_or_else(|| panic!("{text}"));
        assert!(note.contains(git) && note.contains("allowWrite") && note.contains("根目錄"), "{note}");
        assert!(!note.contains("在沙箱外執行"), "{note}");
    }
}

/// 名稱的邊界：`modules/a/b/config` 是受保護的（名稱為 `a/b`）；`worktrees/wt` 本身也是受保護的。
#[test]
fn protected_names_are_bounded_by_the_known_items() {
    let inside = |s: &str| s.split('/').map(String::from).collect::<Vec<_>>();
    // 受保護。
    for path in ["modules/a/b/config", "worktrees/wt", "modules/a/modules/b/hooks/post-checkout", "objects/info/alternates", "modules/a/b", "modules/a/b/hooks/x"] {
        assert!(is_protected(&inside(path)), "{path}");
    }
    // 非受保護：名稱之後的 refs、objects、index.lock 等是模組內的一般檔案。
    for path in ["worktrees/wt/index.lock", "refs/heads/config", "objects/ab/cdef", "modules/a/refs/heads/config", "modules/a/b/index.lock", "modules/a/b/objects/ab/cd"] {
        assert!(!is_protected(&inside(path)), "{path}");
    }
}

/// 拒絕訊息與 `.git` 路徑不在同一行：不加說明。`Permission denied` 不是唯讀掛載的訊息，也不加說明。
#[test]
fn no_note_without_denial_or_git_path_on_the_same_line() {
    assert!(note("ok").is_none());
    assert!(note("hello world").is_none());
    assert!(note("Read-only file system: /w/other/file").is_none());
    assert!(note("Read-only file system\nfatal: could not read /w/.git/config").is_none());
    assert!(note("Permission denied (publickey)\nfatal: Could not read from /w/.git/config").is_none());
}
