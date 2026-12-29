use super::*;

/// 受保護的位置（git 的實際輸出）：說明指出在沙箱外執行，並明示 allowWrite 不開放。
#[test]
fn protected_positions_say_run_outside() {
    for text in [
        "error: could not write config file .git/config: Device or resource busy",
        "fatal: could not create directory of '/w/.git/worktrees/x': Read-only file system",
        "error: could not write config file /w/.git/modules/a/b/config: Device or resource busy",
    ] {
        let note = note(text).unwrap_or_else(|| panic!("{text}"));
        assert!(note.contains("在沙箱外執行") && note.contains("allowWrite 不會開放"), "{note}");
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
    assert!(is_protected(&inside("modules/a/b/config")));
    assert!(is_protected(&inside("worktrees/wt")));
    assert!(is_protected(&inside("modules/a/modules/b/hooks/post-checkout")));
    assert!(is_protected(&inside("objects/info/alternates")));
    assert!(!is_protected(&inside("worktrees/wt/index.lock")));
    assert!(!is_protected(&inside("refs/heads/config")));
    assert!(!is_protected(&inside("objects/ab/cdef")));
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
