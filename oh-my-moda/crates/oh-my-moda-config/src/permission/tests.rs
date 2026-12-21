use super::*;
use crate::permission_rules::RuleDecision;
use serde_json::json;

fn cwd() -> PathBuf {
    PathBuf::from("/work/proj")
}
fn home() -> PathBuf {
    PathBuf::from("/home/tester")
}

// ---- tokenize_bash ----

#[test]
fn tokenize_simple_command() {
    assert_eq!(
        tokenize_bash("git stash").as_deref(),
        Some(&["git".to_string(), "stash".to_string()][..])
    );
}

#[test]
fn tokenize_quoted_argument_with_spaces() {
    assert_eq!(
        tokenize_bash("git commit -m \"fix: a b\"").as_deref(),
        Some(
            &[
                "git".to_string(),
                "commit".to_string(),
                "-m".to_string(),
                "fix: a b".to_string()
            ][..]
        )
    );
}

#[test]
fn tokenize_rejects_shell_metacharacters() {
    for cmd in [
        "cd x && git stash",
        "git stash; rm -rf /",
        "git stash | tee out",
        "cat < in > out",
        "echo `id`",
        "echo $(id)",
        "echo ${HOME}",
        "(subshell)",
        "line1\nline2",
    ] {
        assert!(tokenize_bash(cmd).is_none(), "should reject: {cmd}");
    }
}

#[test]
fn tokenize_rejects_unclosed_quote() {
    assert!(tokenize_bash("echo \"unterminated").is_none());
}

// ---- fs_command_in_cwd ----

fn toks(cmd: &str) -> Vec<String> {
    tokenize_bash(cmd).expect("test command must tokenize")
}

#[test]
fn fs_command_accepts_simple_in_cwd() {
    assert!(fs_command_in_cwd(
        &toks("mkdir -p newdir"),
        &cwd(),
        Some(&home())
    ));
    assert!(fs_command_in_cwd(
        &toks("touch a b c"),
        &cwd(),
        Some(&home())
    ));
    assert!(fs_command_in_cwd(
        &toks("rm -rf build"),
        &cwd(),
        Some(&home())
    ));
    assert!(fs_command_in_cwd(
        &toks("mv old new"),
        &cwd(),
        Some(&home())
    ));
    assert!(fs_command_in_cwd(&toks("cp a b"), &cwd(), Some(&home())));
    assert!(fs_command_in_cwd(
        &toks("ln -s target link"),
        &cwd(),
        Some(&home())
    ));
    assert!(fs_command_in_cwd(
        &toks("rmdir emptydir"),
        &cwd(),
        Some(&home())
    ));
    assert!(fs_command_in_cwd(
        &toks("sed -i s/a/b/ file.txt"),
        &cwd(),
        Some(&home())
    ));
}

#[test]
fn fs_command_rejects_paths_outside_cwd() {
    assert!(!fs_command_in_cwd(
        &toks("rm /etc/passwd"),
        &cwd(),
        Some(&home())
    ));
    assert!(!fs_command_in_cwd(
        &toks("touch /tmp/evil"),
        &cwd(),
        Some(&home())
    ));
    assert!(!fs_command_in_cwd(
        &toks("mkdir ~/outside"),
        &cwd(),
        Some(&home())
    ));
    assert!(!fs_command_in_cwd(
        &toks("rm ../escape"),
        &cwd(),
        Some(&home())
    ));
    assert!(!fs_command_in_cwd(
        &toks("cp /etc/passwd ./copy"),
        &cwd(),
        Some(&home())
    ));
    // cp 目的地逃逸
    assert!(!fs_command_in_cwd(
        &toks("cp a ../../outside"),
        &cwd(),
        Some(&home())
    ));
}

#[test]
fn fs_command_accepts_absolute_paths_inside_cwd() {
    assert!(fs_command_in_cwd(
        &toks("touch /work/proj/sub/file.txt"),
        &cwd(),
        Some(&home())
    ));
    assert!(fs_command_in_cwd(
        &toks("rm /work/proj/./a"),
        &cwd(),
        Some(&home())
    ));
}

#[test]
fn fs_command_rejects_sed_write_out_of_tree() {
    assert!(!fs_command_in_cwd(
        &toks("sed -i s/a/b/w /etc/cron.d/x file.txt"),
        &cwd(),
        Some(&home())
    ));
    assert!(!fs_command_in_cwd(
        &toks("sed -i 's/a/b/w/abs/path' file.txt"),
        &cwd(),
        Some(&home())
    ));
}

#[test]
fn fs_command_respects_target_directory_flag() {
    assert!(fs_command_in_cwd(
        &toks("mv -t /work/proj/dest a b"),
        &cwd(),
        Some(&home())
    ));
    assert!(!fs_command_in_cwd(
        &toks("mv -t /etc a"),
        &cwd(),
        Some(&home())
    ));
    assert!(!fs_command_in_cwd(
        &toks("cp --target-directory=/etc a"),
        &cwd(),
        Some(&home())
    ));
    assert!(!fs_command_in_cwd(
        &toks("cp -t/etc a"),
        &cwd(),
        Some(&home())
    ));
}

#[test]
fn fs_command_rejects_non_fs_commands() {
    assert!(!fs_command_in_cwd(
        &toks("git stash"),
        &cwd(),
        Some(&home())
    ));
    assert!(!fs_command_in_cwd(
        &toks("curl http://127.0.0.1"),
        &cwd(),
        Some(&home())
    ));
    // 環境變數前綴不是 FS 指令
    assert!(!fs_command_in_cwd(
        &toks("FOO=bar mkdir x"),
        &cwd(),
        Some(&home())
    ));
}

#[test]
fn classify_bash_complex_command_is_other() {
    let args = json!({"command": "cd x && mkdir y"});
    assert_eq!(
        classify_tool("bash", &args, &cwd(), Some(&home()), true),
        ToolClass::Other
    );
    let args = json!({"command": "mkdir -p y"});
    assert_eq!(
        classify_tool("bash", &args, &cwd(), Some(&home()), true),
        ToolClass::FsCommandInCwd
    );
    let args = json!({"command": "ls"});
    assert_eq!(
        classify_tool("bash", &args, &cwd(), Some(&home()), true),
        ToolClass::Other
    );
}

#[test]
fn classify_tool_mapping() {
    let args = json!({});
    assert_eq!(
        classify_tool("read", &args, &cwd(), Some(&home()), true),
        ToolClass::ReadOnly
    );
    assert_eq!(
        classify_tool("glob", &args, &cwd(), Some(&home()), true),
        ToolClass::ReadOnly
    );
    assert_eq!(
        classify_tool("grep", &args, &cwd(), Some(&home()), true),
        ToolClass::ReadOnly
    );
    assert_eq!(
        classify_tool("write", &args, &cwd(), Some(&home()), true),
        ToolClass::FileEdit
    );
    assert_eq!(
        classify_tool("edit", &args, &cwd(), Some(&home()), true),
        ToolClass::FileEdit
    );
    assert_eq!(
        classify_tool("unknown_tool", &args, &cwd(), Some(&home()), true),
        ToolClass::Other
    );
    // 缺少 command 參數 → 無法分類為 fs 指令
    assert_eq!(
        classify_tool("bash", &args, &cwd(), Some(&home()), true),
        ToolClass::Other
    );
}

// ---- deny_read_hit ----

#[test]
fn deny_read_hit_matches_absolute_and_home_prefix() {
    let deny = vec!["~/.ssh".to_string(), "/etc/secrets".to_string()];
    assert_eq!(
        deny_read_hit("cat /home/tester/.ssh/id_rsa", &deny, &cwd(), Some(&home())),
        Some("~/.ssh".to_string())
    );
    assert_eq!(
        deny_read_hit("cat /etc/secrets/prod.env", &deny, &cwd(), Some(&home())),
        Some("/etc/secrets".to_string())
    );
}

#[test]
fn deny_read_hit_miss_and_empty() {
    let deny = vec!["~/.ssh".to_string()];
    assert_eq!(deny_read_hit("ls /tmp", &deny, &cwd(), Some(&home())), None);
    assert_eq!(
        deny_read_hit("cat relative/path.txt", &deny, &cwd(), Some(&home())),
        None
    );
    assert_eq!(
        deny_read_hit("cat /home/tester/.ssh/id_rsa", &[], &cwd(), Some(&home())),
        None
    );
    // 前綴比對須以元件為界：/home/tester/.ssh2 不命中 ~/.ssh
    assert_eq!(
        deny_read_hit(
            "cat /home/tester/.ssh2/known_hosts",
            &deny,
            &cwd(),
            Some(&home())
        ),
        None
    );
}

#[test]
fn deny_read_hit_normalizes_dotdot() {
    let deny = vec!["/etc/secrets".to_string()];
    assert_eq!(
        deny_read_hit(
            "cat /etc/secrets/../secrets/key",
            &deny,
            &cwd(),
            Some(&home())
        ),
        Some("/etc/secrets".to_string())
    );
}

// ---- decide()：矩陣（NFR-153-05 純函式） ----

fn unmatched() -> RuleDecision {
    RuleDecision::Unmatched
}

fn allow() -> RuleDecision {
    RuleDecision::Allow("Bash(cargo *)".to_string())
}

fn ask() -> RuleDecision {
    RuleDecision::Ask("Bash(git push *)".to_string())
}

fn deny() -> RuleDecision {
    RuleDecision::Deny("Bash(rm -rf *)".to_string())
}

#[test]
fn decide_manual_mode() {
    use PermissionMode::Manual;
    let p = PermissionPrompts::User;
    // 唯讀免提示
    assert_eq!(
        decide(
            Manual,
            p,
            true,
            ToolClass::ReadOnly,
            &unmatched(),
            false,
            None,
            "Read(x)"
        ),
        Decision::Allow
    );
    // 寫入類 → 提示
    assert!(matches!(
        decide(
            Manual,
            p,
            true,
            ToolClass::FileEdit,
            &unmatched(),
            false,
            None,
            "Write(x)"
        ),
        Decision::Prompt { .. }
    ));
    assert!(matches!(
        decide(
            Manual,
            p,
            true,
            ToolClass::Other,
            &unmatched(),
            false,
            None,
            "Bash(ls)"
        ),
        Decision::Prompt { .. }
    ));
}

#[test]
fn decide_accept_edits_mode() {
    use PermissionMode::AcceptEdits;
    let p = PermissionPrompts::User;
    assert_eq!(
        decide(
            AcceptEdits,
            p,
            true,
            ToolClass::ReadOnly,
            &unmatched(),
            false,
            None,
            "Read(x)"
        ),
        Decision::Allow
    );
    assert_eq!(
        decide(
            AcceptEdits,
            p,
            true,
            ToolClass::FileEdit,
            &unmatched(),
            false,
            None,
            "Write(x)"
        ),
        Decision::Allow
    );
    assert_eq!(
        decide(
            AcceptEdits,
            p,
            true,
            ToolClass::FsCommandInCwd,
            &unmatched(),
            false,
            None,
            "Bash(mkdir x)"
        ),
        Decision::Allow
    );
    assert!(matches!(
        decide(
            AcceptEdits,
            p,
            true,
            ToolClass::Other,
            &unmatched(),
            false,
            None,
            "Bash(curl x)"
        ),
        Decision::Prompt { .. }
    ));
}

#[test]
fn decide_plan_mode() {
    use PermissionMode::Plan;
    let p = PermissionPrompts::User;
    assert_eq!(
        decide(
            Plan,
            p,
            true,
            ToolClass::ReadOnly,
            &unmatched(),
            false,
            None,
            "Read(x)"
        ),
        Decision::Allow
    );
    assert!(matches!(
        decide(
            Plan,
            p,
            true,
            ToolClass::FileEdit,
            &unmatched(),
            false,
            None,
            "Write(x)"
        ),
        Decision::Prompt { .. }
    ));
}

#[test]
fn decide_auto_mode_allows_everything_without_classifier() {
    use PermissionMode::Auto;
    let p = PermissionPrompts::User;
    assert_eq!(
        decide(
            Auto,
            p,
            true,
            ToolClass::Other,
            &unmatched(),
            false,
            None,
            "Bash(curl x)"
        ),
        Decision::Allow
    );
    assert_eq!(
        decide(
            Auto,
            p,
            true,
            ToolClass::FileEdit,
            &unmatched(),
            false,
            None,
            "Write(x)"
        ),
        Decision::Allow
    );
}

#[test]
fn decide_bypass_permissions_allows_but_deny_still_wins() {
    use PermissionMode::BypassPermissions;
    let p = PermissionPrompts::User;
    assert_eq!(
        decide(
            BypassPermissions,
            p,
            true,
            ToolClass::Other,
            &unmatched(),
            false,
            None,
            "Bash(rm -rf /)"
        ),
        Decision::Allow
    );
    // FR-153-05：deny 在 BypassPermissions 下仍生效
    match decide(
        BypassPermissions,
        p,
        true,
        ToolClass::Other,
        &deny(),
        false,
        None,
        "Bash(rm -rf /)",
    ) {
        Decision::Deny { reason } => {
            assert!(reason.contains("denied by settings"));
            assert!(reason.contains("Bash(rm -rf *)"));
        }
        other => panic!("BypassPermissions + deny 規則必須拒絕，實際: {other:?}"),
    }
}

#[test]
fn decide_dont_ask_mode() {
    use PermissionMode::DontAsk;
    let p = PermissionPrompts::User;
    // 未命中 allow → 拒絕
    assert!(matches!(
        decide(
            DontAsk,
            p,
            true,
            ToolClass::ReadOnly,
            &unmatched(),
            false,
            None,
            "Read(x)"
        ),
        Decision::Deny { .. }
    ));
    // allow 命中 → 放行
    assert_eq!(
        decide(
            DontAsk,
            p,
            true,
            ToolClass::Other,
            &allow(),
            false,
            None,
            "Bash(cargo build)"
        ),
        Decision::Allow
    );
    // ask 命中 → 拒絕
    assert!(matches!(
        decide(
            DontAsk,
            p,
            true,
            ToolClass::Other,
            &ask(),
            false,
            None,
            "Bash(git push origin main)"
        ),
        Decision::Deny { .. }
    ));
    // deny 命中 → 拒絕
    assert!(matches!(
        decide(
            DontAsk,
            p,
            true,
            ToolClass::Other,
            &deny(),
            false,
            None,
            "Bash(rm -rf /)"
        ),
        Decision::Deny { .. }
    ));
}

#[test]
fn decide_ask_rule_hits_interactive_prompts_otherwise_denies() {
    use PermissionMode::Manual;
    // 互動 + User → Prompt
    assert!(matches!(
        decide(
            Manual,
            PermissionPrompts::User,
            true,
            ToolClass::Other,
            &ask(),
            false,
            None,
            "Bash(git push *)"
        ),
        Decision::Prompt { .. }
    ));
    // 非互動 → 拒絕
    assert!(matches!(
        decide(
            Manual,
            PermissionPrompts::User,
            false,
            ToolClass::Other,
            &ask(),
            false,
            None,
            "Bash(git push *)"
        ),
        Decision::Deny { .. }
    ));
    // prompts=auto（非互動語意）→ 拒絕（ask 不自動放行）
    assert!(matches!(
        decide(
            Manual,
            PermissionPrompts::Auto,
            false,
            ToolClass::Other,
            &ask(),
            false,
            None,
            "Bash(git push *)"
        ),
        Decision::Deny { .. }
    ));
}

#[test]
fn decide_deny_beats_allow_and_ask() {
    use PermissionMode::Auto;
    // deny 命中時無論 mode 為何都拒絕（此測的是 decide 收到 Deny 決策時的行為）
    match decide(
        Auto,
        PermissionPrompts::User,
        true,
        ToolClass::FileEdit,
        &deny(),
        false,
        None,
        "Write(x)",
    ) {
        Decision::Deny { reason } => assert!(reason.contains("denied by settings")),
        other => panic!("deny 必須優先，實際: {other:?}"),
    }
}

#[test]
fn decide_fail_closed_clamps_allow_to_deny_noninteractive() {
    use PermissionMode::BypassPermissions;
    // 非互動 + fail_closed：即使 allow 命中也不得放行
    match decide(
        BypassPermissions,
        PermissionPrompts::User,
        false,
        ToolClass::Other,
        &allow(),
        true,
        Some("/x/settings.json"),
        "Bash(cargo build)",
    ) {
        Decision::Deny { reason } => assert!(reason.contains("fail-closed")),
        other => panic!("fail-closed 非互動必須拒絕，實際: {other:?}"),
    }
    // fail_closed + Auto 未命中 → 拒絕（原本會 Allow）
    assert!(matches!(
        decide(
            PermissionMode::Auto,
            PermissionPrompts::User,
            false,
            ToolClass::Other,
            &unmatched(),
            true,
            Some("/x"),
            "Bash(ls)"
        ),
        Decision::Deny { .. }
    ));
}

#[test]
fn decide_fail_closed_prompt_from_manual_matrix_is_clamped() {
    // SA-153 迴歸：fail-closed 下 Manual 矩陣產生的 Prompt 不得穿透到
    // prompt_permission 的 auto 路徑（否則 --permission-prompts auto 會被自動放行）。
    use PermissionMode::Manual;
    // 非互動 + Auto 提示：必須拒絕，不得放行
    match decide(
        Manual,
        PermissionPrompts::Auto,
        false,
        ToolClass::Other,
        &unmatched(),
        true,
        Some("/x"),
        "Bash(touch x)",
    ) {
        Decision::Deny { reason } => assert!(reason.contains("fail-closed")),
        other => panic!("fail-closed + prompts=auto 非互動必須拒絕，實際: {other:?}"),
    }
    // 非互動 + Deny 提示：拒絕
    assert!(matches!(
        decide(
            Manual,
            PermissionPrompts::Deny,
            false,
            ToolClass::Other,
            &unmatched(),
            true,
            Some("/x"),
            "Bash(touch x)"
        ),
        Decision::Deny { .. }
    ));
    // 互動 + prompts=User：仍可逐次詢問（FR-153-16）
    assert!(matches!(
        decide(
            Manual,
            PermissionPrompts::User,
            true,
            ToolClass::Other,
            &unmatched(),
            true,
            Some("/x"),
            "Bash(touch x)"
        ),
        Decision::Prompt { .. }
    ));
    // 互動 + prompts=Auto：無人工確認，必須拒絕
    assert!(matches!(
        decide(
            Manual,
            PermissionPrompts::Auto,
            true,
            ToolClass::Other,
            &unmatched(),
            true,
            Some("/x"),
            "Bash(touch x)"
        ),
        Decision::Deny { .. }
    ));
    // Plan 矩陣的 Prompt 同樣受鉗制
    use PermissionMode::Plan;
    assert!(matches!(
        decide(
            Plan,
            PermissionPrompts::Auto,
            false,
            ToolClass::FileEdit,
            &unmatched(),
            true,
            Some("/x"),
            "Write(x)"
        ),
        Decision::Deny { .. }
    ));
}

#[test]
fn decide_manual_mode_allow_rule_allows_without_prompt() {
    // AC-153-09：allow 命中且無 deny/ask → 不提示直接放行（互動模式亦然）
    use PermissionMode::Manual;
    assert_eq!(
        decide(
            Manual,
            PermissionPrompts::User,
            true,
            ToolClass::Other,
            &allow(),
            false,
            None,
            "Bash(cargo *)"
        ),
        Decision::Allow
    );
    // DontAsk + allow → 放行
    assert_eq!(
        decide(
            PermissionMode::DontAsk,
            PermissionPrompts::User,
            true,
            ToolClass::Other,
            &allow(),
            false,
            None,
            "Bash(cargo *)"
        ),
        Decision::Allow
    );
    // allow 不得覆蓋 ask（deny > ask > allow）
    // （此處 allow 與 ask 不同時命中時由 evaluate_rules 保證；此測驗證 decide 對 allow 的放行不搶 ask 的位置）
    assert!(matches!(
        decide(
            Manual,
            PermissionPrompts::User,
            true,
            ToolClass::Other,
            &ask(),
            false,
            None,
            "Bash(git push *)"
        ),
        Decision::Prompt { .. }
    ));
}

#[test]
fn decide_fail_closed_interactive_falls_back_to_prompt() {
    use PermissionMode::Auto;
    // 互動 + prompts=User + fail_closed：Allow 被鉗制為逐次詢問（而非直接放行）
    match decide(
        Auto,
        PermissionPrompts::User,
        true,
        ToolClass::Other,
        &unmatched(),
        true,
        Some("/x"),
        "Bash(ls)",
    ) {
        Decision::Prompt { reason } => assert!(reason.contains("fail-closed")),
        other => panic!("fail-closed 互動應退回逐次詢問，實際: {other:?}"),
    }
    // allow 命中同樣被鉗制
    match decide(
        Auto,
        PermissionPrompts::User,
        true,
        ToolClass::Other,
        &allow(),
        true,
        Some("/x"),
        "Bash(cargo build)",
    ) {
        Decision::Prompt { .. } => {}
        other => panic!("fail-closed 互動 + allow 命中應改為逐次詢問，實際: {other:?}"),
    }
}

#[test]
fn decide_deny_message_contains_rule_and_phrase() {
    // AC-153-10：拒絕訊息須含「denied by settings」與規則原文
    match decide(
        PermissionMode::Manual,
        PermissionPrompts::User,
        true,
        ToolClass::Other,
        &deny(),
        false,
        None,
        "Bash(rm -rf /)",
    ) {
        Decision::Deny { reason } => {
            assert!(reason.contains("denied by settings"));
            assert!(reason.contains("Bash(rm -rf *)"));
        }
        other => panic!("expected Deny, got {other:?}"),
    }
}

#[test]
fn decide_readonly_outside_working_dirs_matrix() {
    use std::path::PathBuf;
    use PermissionMode::{AcceptEdits, Auto, Manual, Plan};
    let p = PermissionPrompts::User;
    let outside = ToolClass::ReadOnlyOutsideWorkingDirs(PathBuf::from("/etc/hosts"));

    // default/manual：範圍外唯讀讀取回 Prompt（不再一律放行，D-067）
    assert!(matches!(
        decide(
            Manual,
            p,
            true,
            outside.clone(),
            &unmatched(),
            false,
            None,
            "Read(/etc/hosts)"
        ),
        Decision::Prompt { .. }
    ));
    // acceptEdits：同樣回 Prompt（D-067）
    assert!(matches!(
        decide(
            AcceptEdits,
            p,
            true,
            outside.clone(),
            &unmatched(),
            false,
            None,
            "Read(/etc/hosts)"
        ),
        Decision::Prompt { .. }
    ));
    // plan：同樣回 Prompt
    assert!(matches!(
        decide(
            Plan,
            p,
            true,
            outside.clone(),
            &unmatched(),
            false,
            None,
            "Read(/etc/hosts)"
        ),
        Decision::Prompt { .. }
    ));
    // auto：維持 cwd 外唯讀放行（REQ-289 OQ-5，不受本項影響）
    assert_eq!(
        decide(
            Auto,
            p,
            true,
            outside,
            &unmatched(),
            false,
            None,
            "Read(/etc/hosts)"
        ),
        Decision::Allow
    );
    // cwd 內唯讀仍直接放行（不受新分支影響）
    assert_eq!(
        decide(
            Manual,
            p,
            true,
            ToolClass::ReadOnly,
            &unmatched(),
            false,
            None,
            "Read(x)"
        ),
        Decision::Allow
    );
}

#[test]
fn path_within_component_boundary() {
    let cwd = cwd();
    assert!(path_within(Path::new("/work/proj/sub/file"), &cwd));
    assert!(path_within(&cwd, &cwd));
    assert!(!path_within(Path::new("/work/project2/file"), &cwd));
    assert!(!path_within(Path::new("/work"), &cwd));
}

#[test]
fn normalize_path_expands_home_and_dotdot() {
    let home = home();
    assert_eq!(
        normalize_path("~/x", &cwd(), Some(&home)),
        PathBuf::from("/home/tester/x")
    );
    assert_eq!(
        normalize_path("a/../b", &cwd(), Some(&home)),
        PathBuf::from("/work/proj/b")
    );
    assert_eq!(
        normalize_path("/abs/./path", &cwd(), Some(&home)),
        PathBuf::from("/abs/path")
    );
}
