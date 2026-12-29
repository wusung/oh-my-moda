use super::*;

/// 受保護的位置：說明指出在沙箱外執行，並明示 allowWrite 不開放。
#[test]
fn protected_positions_say_run_outside() {
    for text in [
        "error: could not write config file /w/.git/config: Device or resource busy",
        "fatal: could not create directory of '/w/.git/worktrees/x': Read-only file system",
        "error: could not write config file /w/.git/modules/sub/config: Read-only file system",
        "fatal: could not set 'remote.o.url': /w/.git/config: Read-only file system",
    ] {
        let note = note(text).unwrap_or_else(|| panic!("{text}"));
        assert!(note.contains("在沙箱外執行") && note.contains("allowWrite 不會開放"), "{note}");
    }
}

/// 整個 `.git` 唯讀（子目錄啟動）：說明指出 `.git` 路徑與 allowWrite、repo 根目錄。
#[test]
fn whole_git_dir_read_only_names_the_git_path() {
    let note = note("fatal: Unable to create '/w/proj/.git/index.lock': Read-only file system").unwrap();
    assert!(note.contains("/w/proj/.git") && note.contains("allowWrite") && note.contains("repo 根目錄"), "{note}");
    assert!(!note.contains("在沙箱外執行"));
}

/// 沒有被拒的訊息，或沒有 `.git` 路徑：不加說明。
#[test]
fn no_note_without_denial_or_git_path() {
    assert!(note("ok").is_none());
    assert!(note("error: Read-only file system: /w/other/file").is_none());
    assert!(note("hello world").is_none());
}
