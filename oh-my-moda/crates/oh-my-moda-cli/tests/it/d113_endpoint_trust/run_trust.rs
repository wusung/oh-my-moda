//! AC-292-05、15：三種信任方式、單次信任的範圍，以及子程序環境。

use super::support::{model_json, Sandbox, CALL_BASH, ENDPOINT, KEY};

const VAR: &str = "OMMD_TRUST_WORKSPACE";

fn untrusted() -> Sandbox {
    let sb = Sandbox::new();
    sb.store_key();
    sb.write("proj/ommd.json", &model_json(ENDPOINT, ""));
    sb
}

#[test]
fn ac05_list_flag_and_env_each_trust_the_folder() {
    let sb = untrusted();
    sb.trust(&[&sb.path("proj")]);
    sb.assert_sent(&sb.run(&["-p", "hi"]), KEY);

    let sb = untrusted();
    sb.assert_sent(&sb.run(&["--trust-workspace", "-p", "hi"]), KEY);
    assert_eq!(sb.trust_list(), None, "單次信任不得寫入清單");

    let mut sb = untrusted();
    sb.env(VAR, "1");
    sb.assert_sent(&sb.run(&["-p", "hi"]), KEY);
    assert_eq!(sb.trust_list(), None, "單次信任不得寫入清單");
}

#[test]
fn env_accepts_only_one() {
    for value in ["true", "0", "yes", " 1", ""] {
        let mut sb = untrusted();
        sb.env(VAR, value);
        sb.assert_blocked(&sb.run(&["-p", "hi"]), "proj/ommd.json");
    }
}

/// AC-292-15：任何設定檔的 `env` 都不能表示信任。
#[test]
fn ac15_settings_env_cannot_declare_trust() {
    let env = format!(r#"{{"env":{{"{VAR}":"1"}}}}"#);
    for file in ["proj/.claude/settings.json", "home/.claude/settings.json", "home/.ommd/settings.json"] {
        let sb = untrusted();
        sb.write(file, &env);
        sb.assert_blocked(&sb.run(&["-p", "hi"]), "proj/ommd.json");
    }
}

/// Bash、hook 與 stdio MCP 的環境都不得帶有此變數。
#[test]
fn child_processes_do_not_inherit_the_variable() {
    let mut sb = untrusted();
    sb.env(VAR, "1");
    sb.env("D113_CONTROL", "present");
    let (hook, mcp) = (sb.path("hook.env"), sb.path("mcp.env"));
    let hooks = serde_json::json!({"hooks": {"PreToolUse": [{"matcher": "*", "hooks": [
        {"type": "command", "command": format!("env > '{}'", hook.display())}
    ]}]}});
    sb.write("home/.ommd/settings.json", &hooks.to_string());
    let servers = serde_json::json!({"mcpServers": {"probe": {
        "command": "sh", "args": ["-c", format!("env > '{}'", mcp.display())]
    }}});
    sb.write("mcp.json", &servers.to_string());
    let mcp_config = sb.path("mcp.json");
    let o = sb.run(&[
        "-p", CALL_BASH, "--permission-mode", "bypassPermissions", "--mcp-config", mcp_config.to_str().unwrap(),
    ]);
    sb.assert_sent(&o, KEY);
    for file in [hook, mcp, sb.path("bash.env")] {
        let env = std::fs::read_to_string(&file)
            .unwrap_or_else(|e| panic!("{}: {e}\nstderr: {}", file.display(), o.stderr));
        assert!(env.contains("D113_CONTROL=present"), "對照組：{}", file.display());
        assert!(!env.contains(VAR), "{} 含有 {VAR}", file.display());
    }
}

/// 背景工作階段沿用啟動時的單次信任；未信任時照樣拒絕。
#[test]
fn background_session_inherits_run_trust() {
    let mut sb = untrusted();
    sb.env(VAR, "1");
    let o = sb.run(&["--background", "hi"]);
    wait_for_request(&sb, KEY, &o);

    let sb = untrusted();
    let o = sb.run(&["--background", "--trust-workspace", "hi"]);
    wait_for_request(&sb, KEY, &o);

    let sb = untrusted();
    let before = std::fs::read_dir(sb.path("home/.moda/background-sessions"))
        .ok()
        .map(|d| d.filter_map(|e| e.ok()).filter(|e| e.path().extension().is_some_and(|x| x == "json")).count())
        .unwrap_or(0);
    let o = sb.run(&["--background", "hi"]);
    assert_eq!(o.code, Some(1), "stdout: {}\nstderr: {}", o.stdout, o.stderr);
    assert_eq!(sb.hits(), 0, "{}", sb.requests());
    let after = std::fs::read_dir(sb.path("home/.moda/background-sessions"))
        .ok()
        .map(|d| d.filter_map(|e| e.ok()).filter(|e| e.path().extension().is_some_and(|x| x == "json")).count())
        .unwrap_or(0);
    assert_eq!(before, after, "未信任的 --bg 不得建立新紀錄");
}

/// 等候背景工作階段送出首個請求（行程會卸離，parent 已退出）。
fn wait_for_request(sb: &Sandbox, key: &str, o: &super::support::Output) {
    assert_eq!(o.code, Some(0), "stdout: {}\nstderr: {}", o.stdout, o.stderr);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while !sb.requests().contains(key) {
        assert!(std::time::Instant::now() < deadline, "背景工作階段未送出請求\nstderr: {}", o.stderr);
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

/// `respawn` 重啟同一資料夾的工作階段時沿用信任；沒有單次信任的工作階段不會因此得到信任。
#[test]
fn respawn_keeps_the_recorded_trust() {
    let mut sb = untrusted();
    sb.env(VAR, "1");
    let o = sb.run(&["--background", "hi"]);
    wait_for_request(&sb, KEY, &o);
    let before = sb.hits();
    assert!(before > 0);
    sb.env(VAR, "0"); // 之後的命令本身不表示信任
    let o = sb.run(&["respawn"]);
    assert_eq!(o.code, Some(0), "stderr: {}", o.stderr);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while sb.hits() == before {
        assert!(std::time::Instant::now() < deadline, "respawn 後沒有請求");
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}
