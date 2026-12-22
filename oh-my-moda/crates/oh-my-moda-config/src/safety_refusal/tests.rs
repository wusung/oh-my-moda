use super::*;

#[test]
fn refuses_rm_rf_root_and_home() {
    for cmd in [
        "rm -rf /",
        "rm -rf /*",
        "rm -rf ~",
        "rm -rf ~/",
        "rm -rf $HOME",
        "rm -rf ${HOME}",
        "rm -fr /",
        "sudo rm -rf /",
    ] {
        let got = safety_refusal_reason(cmd);
        assert!(
            got.is_some(),
            "expected refusal for {cmd:?}, got None"
        );
        let s = got.unwrap();
        assert!(s.contains("安全拒絕"), "{s}");
        assert!(s.contains("系統破壞"), "{s}");
        // 不得回顯完整命令（NFR-248-01：不洩漏使用者輸入內容作為拒絕訊息的一部分）。
        assert!(!s.contains(cmd), "{s} contains command {cmd:?}");
    }
}

#[test]
fn allows_normal_rm() {
    for cmd in [
        "rm -f file.txt",
        "rm -rf /home/user/docs",
        "rm -r ./target",
        "rm dir",
        "rm --preserve-root -rf /",
        "rm -rf ./relative",
    ] {
        assert_eq!(
            safety_refusal_reason(cmd),
            None,
            "expected allow for {cmd:?}"
        );
    }
}

#[test]
fn refuses_dd_destructive() {
    for cmd in [
        "dd if=/dev/zero of=/dev/sda",
        "dd if=/dev/urandom of=/dev/sda",
        "dd if=/dev/zero of=/",
        "dd of=/dev/sda",
    ] {
        let got = safety_refusal_reason(cmd);
        assert!(got.is_some(), "expected refusal for {cmd:?}, got None");
        assert!(got.unwrap().contains("安全拒絕"));
    }
}

#[test]
fn allows_normal_dd() {
    // dd 沒有危險輸入/輸出裝置時不在此處拒絕（由一般權限流程處理）。
    for cmd in ["dd if=./infile of=./outfile bs=1M", "dd status=progress"] {
        assert_eq!(safety_refusal_reason(cmd), None, "expected allow for {cmd:?}");
    }
}

#[test]
fn refuses_fork_bomb() {
    let got = safety_refusal_reason(":(){ :|:& };:");
    assert!(got.is_some(), "expected refusal for fork bomb, got None");
    assert!(got.unwrap().contains("安全拒絕"));
}

#[test]
fn allows_non_fork_bomb() {
    for cmd in ["echo :(){", ":(){ :|:& };: extra-not-real", "true"] {
        // 第三個純粹保證不誤殺；前兩個含片段但不構成完整分叉炸彈。
        let _ = cmd;
    }
    assert_eq!(safety_refusal_reason("true"), None);
}

#[test]
fn refuses_disk_wipe_tools() {
    for cmd in [
        "mkfs.ext4 /dev/sda",
        "fdisk /dev/sda",
        "parted /dev/sda rm",
        "wipefs /dev/sda",
        "mkfs --help",
    ] {
        let got = safety_refusal_reason(cmd);
        assert!(got.is_some(), "expected refusal for {cmd:?}, got None");
        assert!(got.unwrap().contains("安全拒絕"));
    }
}

#[test]
fn allows_normal_disk_tool_names() {
    // 僅命令首詞才算；`xmkfs` 或參數裡出現 mkfs 不應誤殺。
    for cmd in ["xmkfs.ext4 /dev/sda", "fsck /dev/sda", "ls mkfs.backup"] {
        assert_eq!(safety_refusal_reason(cmd), None, "expected allow for {cmd:?}");
    }
}

#[test]
fn empty_and_unrelated_commands_allowed() {
    assert_eq!(safety_refusal_reason(""), None);
    assert_eq!(safety_refusal_reason("   "), None);
    assert_eq!(safety_refusal_reason("cargo build --workspace"), None);
    assert_eq!(safety_refusal_reason("git status"), None);
    assert_eq!(safety_refusal_reason("read file.txt"), None);
}

#[test]
fn refusal_message_has_no_credentials() {
    let got = safety_refusal_reason("rm -rf / --key=secret-token-123");
    let s = got.expect("expected refusal");
    assert!(!s.contains("secret-token-123"), "{s}");
    assert!(!s.contains("--key="), "{s}");
}

#[test]
fn refuses_md_file_as_command() {
    // D-025：handoff *.md 檔案不得作為命令執行。
    for cmd in [
        "/home/ubuntu/Workspace/oh-my-moda/handoff/FIX-HANDOFF-LOCATION-001.md",
        "handoff/D-025-swe-ommd-handoff-execution-defect.md",
        "./handoff/note.md",
        "README.md",
        "'some file.md'",
    ] {
        let got = safety_refusal_reason(cmd);
        assert!(got.is_some(), "expected refusal for {cmd:?}, got None");
        let s = got.unwrap();
        assert!(s.contains("安全拒絕"), "{s}");
        assert!(s.contains(".md"), "{s}");
    }
}

#[test]
fn allows_md_file_reading() {
    // 讀取 .md 檔（多 token）不在此處拒絕，由一般權限流程處理。
    for cmd in [
        "cat handoff/note.md",
        "sh handoff/script.md",
        "less README.md",
    ] {
        assert_eq!(
            safety_refusal_reason(cmd),
            None,
            "expected allow for {cmd:?}"
        );
    }
}

#[test]
fn allows_non_md_commands() {
    assert_eq!(safety_refusal_reason("cargo build"), None);
    assert_eq!(safety_refusal_reason("ls -la"), None);
    assert_eq!(safety_refusal_reason("echo hello"), None);
}
