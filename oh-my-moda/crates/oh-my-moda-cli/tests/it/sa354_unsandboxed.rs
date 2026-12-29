//! SA-354（REQ-073 FR-073-20）端到端：Bash `dangerouslyDisableSandbox: true` 要求在沙箱外執行，並經權限判定。
//!
//! 以 127.0.0.1 模型 stub 觸發 Bash，直接看磁碟結果。`mytool` 放在 PATH 最前面，把參數附加到
//! `$HOME/outside.log`（工作目錄外的檔案）：寫得到即為沙箱外執行，寫不到即為沙箱內或被拒絕。
//! 權限拒絕的結果內容含 `Run outside of the sandbox`；沙箱內寫入失敗則不含。
//! 需要真實沙箱的測試在 `bwrap` 無法使用時印出 `SKIPPED` 與原因，不代表通過；
//! 設 `OMMD_TEST_REQUIRE_BWRAP=1` 時改為失敗。
#![cfg(target_os = "linux")]

use crate::sa314_support::{bash, call, Env, Run};
use serde_json::{json, Value};
use std::fs::{create_dir_all, set_permissions, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

const PARAM: &str = "dangerouslyDisableSandbox";

/// `bwrap` 能否建立沙箱。
fn probe_bwrap() -> Result<(), String> {
    const PROBE: [&str; 11] =
        ["--ro-bind", "/", "/", "--dev", "/dev", "--proc", "/proc", "--unshare-user", "--disable-userns", "--unshare-pid", "true"];
    match Command::new("bwrap").args(PROBE).output() {
        Ok(out) if out.status.success() => Ok(()),
        Ok(out) => Err(format!("bwrap 無法使用：{}", String::from_utf8_lossy(&out.stderr).trim())),
        Err(e) => Err(format!("bwrap 無法使用：{e}")),
    }
}

/// 與產品的 `availability.rs` 條件相同：`bwrap` 可用。
fn probe_sandbox() -> Result<(), String> {
    probe_bwrap()
}

fn available(test: &str, probe: Result<(), String>) -> bool {
    let Err(reason) = probe else { return true };
    assert!(std::env::var_os("OMMD_TEST_REQUIRE_BWRAP").is_none(), "{reason}");
    use std::io::Write;
    let _ = writeln!(std::io::stderr(), "SKIPPED（未驗證）{test}：{reason}");
    false
}

macro_rules! require_bwrap {
    ($name:literal) => {
        if !available($name, probe_sandbox()) {
            return;
        }
    };
}

/// `dir/mytool`：把參數附加到 `dir/outside.log`（工作目錄外）。
fn install_mytool(dir: &Path) -> PathBuf {
    create_dir_all(dir).unwrap();
    let path = dir.join("mytool");
    std::fs::write(&path, "#!/bin/sh\necho \"$@\" >> \"$HOME/outside.log\"\n").unwrap();
    set_permissions(&path, Permissions::from_mode(0o755)).unwrap();
    path
}

/// PATH 最前面放 `mytool`。
fn with_mytool(env: Env, mytool: &Path) -> Env {
    let bin = env.at("bin");
    create_dir_all(&bin).unwrap();
    std::fs::copy(mytool, bin.join("mytool")).unwrap();
    set_permissions(bin.join("mytool"), Permissions::from_mode(0o755)).unwrap();
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
    env.var("PATH", &path)
}

fn env_sandbox(enabled: bool, allow_unsandboxed: Option<bool>) -> Env {
    let mut s = json!({"enabled": enabled});
    if let Some(v) = allow_unsandboxed {
        s.as_object_mut().unwrap().insert("allowUnsandboxedCommands".to_string(), json!(v));
    }
    Env::new().setting("sandbox", s).var("OMMD_TRUST_WORKSPACE", "1")
}

fn enabled() -> Env {
    env_sandbox(true, Some(true))
}

/// 依序送出一組 Bash 工具呼叫，回傳工具執行結果。
fn run_cmds(env: &Env, calls: Vec<Value>) -> Run {
    env.print(&[], calls.iter().map(|c| call("bash", c.clone())).collect())
}

fn param(command: &str) -> Value {
    json!({"command": command, PARAM: true})
}

fn plain(command: &str) -> Value {
    json!({"command": command})
}

fn outside_log(env: &Env) -> PathBuf {
    env.at("home/outside.log")
}

fn assert_refused(run: &Run, i: usize) {
    let (text, is_error) = run.result(i);
    assert!(is_error, "第 {i} 個命令應被拒絕：{text}");
    assert!(
        text.contains("Run outside of the sandbox"),
        "第 {i} 個命令應為沙箱外執行拒絕：{text}"
    );
}

fn assert_written(env: &Env) {
    assert!(outside_log(env).exists(), "outside.log 應被寫入：{:?}", outside_log(env));
}

fn assert_not_written(env: &Env) {
    assert!(!outside_log(env).exists(), "outside.log 不應被寫入：{:?}", outside_log(env));
}

/// 清除外部日誌，避免跨測試殘留。
fn clear_log(env: &Env) {
    let _ = std::fs::remove_file(outside_log(env));
}

#[test]
fn default_param_true_is_refused() {
    require_bwrap!("default_param_true_is_refused");
    let sb = enabled();
    let mytool = install_mytool(&sb.at("ext"));
    let env = with_mytool(sb, &mytool);
    let run = run_cmds(&env, vec![param("mytool x")]);
    assert_refused(&run, 0);
    assert_not_written(&env);
}

#[test]
fn bypass_permissions_param_true_writes() {
    require_bwrap!("bypass_permissions_param_true_writes");
    let sb = enabled().setting(
        "permissions",
        json!({"mode": "bypassPermissions", "allow": ["Bash"]}),
    );
    let mytool = install_mytool(&sb.at("ext"));
    let env = with_mytool(sb, &mytool);
    let run = run_cmds(&env, vec![param("mytool x")]);
    assert!(!run.result(0).1, "bypassPermissions 應放行沙箱外執行：{:?}", run.result(0));
    assert_written(&env);
}

#[test]
fn bypass_permissions_plain_runs_inside() {
    require_bwrap!("bypass_permissions_plain_runs_inside");
    let sb = enabled().setting(
        "permissions",
        json!({"mode": "bypassPermissions", "allow": ["Bash"]}),
    );
    let mytool = install_mytool(&sb.at("ext"));
    let env = with_mytool(sb, &mytool);
    let run = run_cmds(&env, vec![plain("mytool x")]);
    assert!(run.result(0).1, "沙箱內寫入 $HOME 應失敗：{:?}", run.result(0));
    assert_not_written(&env);
}

#[test]
fn allow_mytool_star_all_modes_write() {
    require_bwrap!("allow_mytool_star_all_modes_write");
    for mode in ["Manual", "AcceptEdits", "DontAsk", "BypassPermissions", "Auto", "Plan"] {
        let sb = enabled().setting(
            "permissions",
            json!({"mode": mode, "allow": ["Bash(mytool *)"]}),
        );
        let mytool = install_mytool(&sb.at("ext"));
        let env = with_mytool(sb, &mytool);
        let run = run_cmds(&env, vec![param("mytool x")]);
        assert!(!run.result(0).1, "{mode} 應放行 Bash(mytool *) 的沙箱外執行：{:?}", run.result(0));
        assert_written(&env);
        clear_log(&env);
    }
}

#[test]
fn broad_bash_allow_rules_do_not_count_outside() {
    require_bwrap!("broad_bash_allow_rules_do_not_count_outside");
    for rule in ["Bash", "Bash(*)", "Bash(**)", "Bash(dangerouslyDisableSandbox:true)"] {
        let sb = enabled().setting("permissions", json!({"allow": [rule]}));
        let mytool = install_mytool(&sb.at("ext"));
        let env = with_mytool(sb, &mytool);
        let run = run_cmds(&env, vec![param("mytool x")]);
        assert_refused(&run, 0);
        assert_not_written(&env);
        clear_log(&env);
    }
}

#[test]
fn broad_bash_allow_plain_runs_inside() {
    require_bwrap!("broad_bash_allow_plain_runs_inside");
    let sb = enabled().setting("permissions", json!({"allow": ["Bash"]}));
    let mytool = install_mytool(&sb.at("ext"));
    let env = with_mytool(sb, &mytool);
    let run = run_cmds(&env, vec![plain("mytool x")]);
    assert!(run.result(0).1, "沙箱內寫入 $HOME 應失敗：{:?}", run.result(0));
    assert_not_written(&env);
}

#[test]
fn accept_edits_touch_param_true_refused() {
    require_bwrap!("accept_edits_touch_param_true_refused");
    let sb = enabled().setting(
        "permissions",
        json!({"mode": "acceptEdits", "allow": ["Bash"]}),
    );
    let mytool = install_mytool(&sb.at("ext"));
    let env = with_mytool(sb, &mytool);
    // 參數 true：touch 重分類為 Other，acceptEdits 非互動下拒絕。
    let run = run_cmds(&env, vec![param("touch a")]);
    assert_refused(&run, 0);
    assert_not_written(&env);

    // 不帶參數：touch 是 ReadOnlyCommand，acceptEdits 放行，沙箱內寫入 $HOME 失敗。
    let run = run_cmds(&env, vec![plain("touch a")]);
    assert!(run.result(0).1, "沙箱內寫入 $HOME 應失敗：{:?}", run.result(0));
    assert_not_written(&env);
}

#[test]
fn default_ls_param_true_refused() {
    require_bwrap!("default_ls_param_true_refused");
    let sb = enabled();
    let mytool = install_mytool(&sb.at("ext"));
    let env = with_mytool(sb, &mytool);
    let run = run_cmds(&env, vec![param("ls")]);
    assert_refused(&run, 0);
    assert_not_written(&env);

    let run = run_cmds(&env, vec![plain("ls")]);
    assert!(!run.result(0).1, "ls 不帶參數應成功：{:?}", run.result(0));
    assert_not_written(&env);
}

#[test]
fn bypass_permissions_user_false_no_write() {
    require_bwrap!("bypass_permissions_user_false_no_write");
    let sb = env_sandbox(true, Some(false)).setting(
        "permissions",
        json!({"mode": "bypassPermissions", "allow": ["Bash"]}),
    );
    let mytool = install_mytool(&sb.at("ext"));
    let env = with_mytool(sb, &mytool);
    let run = run_cmds(&env, vec![param("mytool x")]);
    assert!(run.result(0).1, "使用者層 false 應在沙箱內執行：{:?}", run.result(0));
    assert!(!run.result(0).0.contains("Run outside of the sandbox"), "不應是權限拒絕：{:?}", run.result(0));
    assert_not_written(&env);
}

#[test]
fn bypass_permissions_project_unset_defaults_true() {
    require_bwrap!("bypass_permissions_project_unset_defaults_true");
    // 未寫 allowUnsandboxedCommands → 預設 true；bypass + requested 且 honored → 寫入。
    let sb = env_sandbox(true, None).setting(
        "permissions",
        json!({"mode": "bypassPermissions", "allow": ["Bash"]}),
    );
    let mytool = install_mytool(&sb.at("ext"));
    let env = with_mytool(sb, &mytool);
    let run = run_cmds(&env, vec![param("mytool x")]);
    assert!(!run.result(0).1, "未寫時預設允許：{:?}", run.result(0));
    assert_written(&env);
}

#[test]
fn bypass_permissions_parameter_rules() {
    require_bwrap!("bypass_permissions_parameter_rules");
    for key in ["ask", "deny"] {
        let sb = enabled().setting(
            "permissions",
            json!({"mode": "bypassPermissions", "allow": ["Bash"], key: ["Bash(dangerouslyDisableSandbox:true)"]}),
        );
        let mytool = install_mytool(&sb.at("ext"));
        let env = with_mytool(sb, &mytool);
        let run = run_cmds(&env, vec![param("mytool x")]);
        assert_refused(&run, 0);
        assert_not_written(&env);

        // 參數規則命中時，不帶參數的命令仍在沙箱內執行（寫入失敗，非權限拒絕）。
        let run = run_cmds(&env, vec![plain("mytool x")]);
        assert!(run.result(0).1, "沙箱內寫入 $HOME 應失敗：{:?}", run.result(0));
        assert!(!run.result(0).0.contains("Run outside of the sandbox"), "不應是權限拒絕：{:?}", run.result(0));
        assert_not_written(&env);
        clear_log(&env);
    }
}

#[test]
fn fail_if_unavailable_no_bwrap_refused() {
    let broken = "#!/bin/sh\necho 'bwrap: No permissions to create new namespace' >&2\nexit 1\n";
    let bin = std::env::temp_dir().join(format!("ommd-sa354-{}", std::process::id()));
    create_dir_all(&bin).unwrap();
    let bwrap = bin.join("bwrap");
    std::fs::write(&bwrap, broken).unwrap();
    set_permissions(&bwrap, Permissions::from_mode(0o755)).unwrap();
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());

    let sb = env_sandbox(true, Some(true))
        .setting("sandbox", json!({"enabled": true, "failIfUnavailable": true}))
        .setting("permissions", json!({"mode": "bypassPermissions", "allow": ["Bash"]}))
        .var("PATH", &path);
    let mytool = install_mytool(&sb.at("ext"));
    let env = with_mytool(sb, &mytool);
    let run = run_cmds(&env, vec![param("mytool x")]);
    assert!(run.result(0).1, "failIfUnavailable 且無 bwrap 應拒絕：{:?}", run.result(0));
    assert_not_written(&env);
}

#[test]
fn background_param_true_bypass_writes_default_not() {
    require_bwrap!("background_param_true_bypass_writes_default_not");
    for (mode, expect_write) in [("bypassPermissions", true), ("Manual", false)] {
        let sb = enabled().setting(
            "permissions",
            json!({"mode": mode, "allow": ["Bash"]}),
        );
        let mytool = install_mytool(&sb.at("ext"));
        let env = with_mytool(sb, &mytool);
        let script = move |turn: usize, _: &[crate::sa314_support::ToolResult]| -> Option<crate::sa314_support::Call> {
            if turn == 0 {
                Some(call(
                    "bash",
                    json!({"command": "mytool bg", PARAM: true, "run_in_background": true}),
                ))
            } else {
                None
            }
        };
        let run = env.print_with(&[], script);
        if expect_write {
            assert_written(&env);
        } else {
            assert_not_written(&env);
        }
        clear_log(&env);
    }
}

#[test]
fn sandbox_disabled_param_true_same_as_plain() {
    let sb = env_sandbox(false, Some(true));
    let mytool = install_mytool(&sb.at("ext"));
    let env = with_mytool(sb, &mytool);
    let run = run_cmds(&env, vec![param("mytool x")]);
    assert!(run.result(0).1, "沙箱未啟用時寫入 $HOME 應失敗：{:?}", run.result(0));
    assert_not_written(&env);

    let run = run_cmds(&env, vec![plain("mytool x")]);
    assert!(run.result(0).1, "對照：沙箱未啟用時寫入 $HOME 應失敗：{:?}", run.result(0));
    assert_not_written(&env);
}
