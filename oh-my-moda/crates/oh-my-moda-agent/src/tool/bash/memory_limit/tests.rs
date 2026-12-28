//! SA-191 第 3 段：`systemd-run` 與 `systemctl` 的參數組法、未設定時的命令。

use super::linux::{property_args, scope_args, slice_pid};
use super::launcher;
use std::path::Path;

#[test]
fn scope_args_never_expand_environment_and_always_describe() {
    let args = scope_args("ommd-tool-1-abcd1234.slice");
    assert!(args.iter().any(|a| a == "--expand-environment=no"), "{args:?}");
    assert!(args.iter().any(|a| a == "--description=ommd-tool"), "{args:?}");
    assert!(args.iter().any(|a| a == "--slice=ommd-tool-1-abcd1234.slice"), "{args:?}");
    assert!(args.iter().any(|a| a == "--scope") && args.iter().any(|a| a == "--user"), "{args:?}");
}

#[test]
fn property_args_cap_memory_without_swap() {
    let args = property_args("ommd-tool-1-abcd1234.slice", 67_108_864);
    assert_eq!(
        args,
        ["--user", "set-property", "--runtime", "ommd-tool-1-abcd1234.slice", "MemoryMax=67108864", "MemorySwapMax=0"]
    );
}

#[test]
fn slice_pid_reads_only_matching_names() {
    assert_eq!(slice_pid("ommd-tool-1234-abcd1234.slice"), Some(1234));
    assert_eq!(slice_pid("ommd-tool-x-abc.slice"), None);
    assert_eq!(slice_pid("user-1000.slice"), None);
    assert_eq!(slice_pid("ommd-tool-12-ab.service"), None);
}

/// 未設定 `CLAUDE_CODE_TOOL_MEMORY_LIMIT` 時，命令與參數和 `sensitive_command` 相同，不加 systemd-run。
#[test]
fn launcher_without_limit_is_the_plain_command() {
    let cmd = launcher(Path::new("/bin/sh"));
    assert_eq!(cmd.get_program(), "/bin/sh");
    assert_eq!(cmd.get_args().count(), 0);
}
