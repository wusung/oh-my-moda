//! SA-191 第 3 段：`systemd-run` 與 `systemctl` 的參數組法、slice 名稱、cgroup 判斷、未設定時的命令。

use super::linux::{events_say_empty, property_args, scope_args, slice_name, slice_pid};
use super::launcher;
use std::path::Path;

#[test]
fn slice_name_has_no_hyphen_before_suffix() {
    let name = slice_name(1234, "abcd1234");
    assert_eq!(name, "ommd_tool_1234_abcd1234.slice");
    assert!(!name.strip_suffix(".slice").unwrap().contains('-'), "{name}");
}

#[test]
fn scope_args_never_expand_environment_and_always_describe() {
    let args = scope_args("ommd_tool_1_abcd1234.slice");
    assert!(args.iter().any(|a| a == "--expand-environment=no"), "{args:?}");
    assert!(args.iter().any(|a| a == "--description=ommd-tool"), "{args:?}");
    assert!(args.iter().any(|a| a == "--property=OOMPolicy=continue"), "{args:?}");
    assert!(args.iter().any(|a| a == "--slice=ommd_tool_1_abcd1234.slice"), "{args:?}");
    assert!(args.iter().any(|a| a == "--scope") && args.iter().any(|a| a == "--user"), "{args:?}");
}

#[test]
fn property_args_cap_memory_without_swap() {
    let args = property_args("ommd_tool_1_abcd1234.slice", 67_108_864);
    assert_eq!(
        args,
        ["--user", "set-property", "--runtime", "ommd_tool_1_abcd1234.slice", "MemoryMax=67108864", "MemorySwapMax=0"]
    );
}

#[test]
fn slice_pid_reads_only_matching_names() {
    assert_eq!(slice_pid("ommd_tool_1234_abcd1234.slice"), Some(1234));
    assert_eq!(slice_pid("ommd_tool_x_abc.slice"), None);
    assert_eq!(slice_pid("user_1000.slice"), None);
    assert_eq!(slice_pid("ommd_tool_12_ab.service"), None);
    assert_eq!(slice_pid("ommd-tool-12-ab.slice"), None);
}

#[test]
fn populated_zero_line_means_empty() {
    assert!(events_say_empty("populated 0\nfrozen 0\n"));
    assert!(!events_say_empty("populated 1\nfrozen 0\n"));
    assert!(!events_say_empty(""));
}

/// 未設定 `CLAUDE_CODE_TOOL_MEMORY_LIMIT` 時，命令與參數和 `sensitive_command` 相同，不加 systemd-run。
#[test]
fn launcher_without_limit_is_the_plain_command() {
    let cmd = launcher(Path::new("/bin/sh"));
    assert_eq!(cmd.get_program(), "/bin/sh");
    assert_eq!(cmd.get_args().count(), 0);
}
