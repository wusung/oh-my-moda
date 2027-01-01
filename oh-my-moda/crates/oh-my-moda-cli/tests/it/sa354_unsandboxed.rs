//! SA-354（REQ-073 FR-073-20）端到端：Bash 以 `dangerouslyDisableSandbox: true` 要求在沙箱外執行。
//!
//! `mytool` 在 `PATH` 最前面，把參數附加到工作目錄外的 `outside.log`。檔案有寫入＝在沙箱外執行。
//! 沒有寫入時以工具結果分辨：權限拒絕含 `Run outside of the sandbox`；在沙箱內執行則是寫入
//! `outside.log` 失敗。`bwrap` 無法使用時印出 `SKIPPED（未驗證）`，不代表通過；設
//! `OMMD_TEST_REQUIRE_BWRAP=1` 時改為失敗。
#![cfg(target_os = "linux")]

use crate::d214_support::Term;
use crate::d217_support::stub::{text, Reply, Stub};
use crate::d217_support::Sandbox;
use crate::sa314_support::{call, wait_for, Call, Env, Run, ToolResult};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

const PARAM: &str = "dangerouslyDisableSandbox";
const RULE: &str = "Bash(dangerouslyDisableSandbox:true)";
const REFUSED: &str = "Run outside of the sandbox";

pub(crate) fn bwrap_works() -> bool {
    const PROBE: [&str; 11] =
        ["--ro-bind", "/", "/", "--dev", "/dev", "--proc", "/proc", "--unshare-user", "--disable-userns", "--unshare-pid", "true"];
    let reason = match Command::new("bwrap").args(PROBE).output() {
        Ok(out) if out.status.success() => return true,
        Ok(out) => String::from_utf8_lossy(&out.stderr).trim().to_string(),
        Err(e) => e.to_string(),
    };
    assert!(std::env::var_os("OMMD_TEST_REQUIRE_BWRAP").is_none(), "bwrap 無法使用：{reason}");
    let _ = writeln!(std::io::stderr(), "SKIPPED（未驗證）bwrap 無法使用：{reason}");
    false
}

fn install(dir: &Path, name: &str, script: &str) {
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(dir.join(name), script).unwrap();
    std::fs::set_permissions(dir.join(name), std::fs::Permissions::from_mode(0o755)).unwrap();
}

fn mytool(log: &Path) -> String {
    format!("#!/bin/sh\necho \"$@\" >> '{}'\n", log.display())
}

fn path_with(bin: &Path) -> String {
    format!("{}:{}", bin.display(), std::env::var("PATH").unwrap())
}

fn env(sandbox: Value, permissions: Value) -> Env {
    let env = Env::new().setting("sandbox", sandbox).setting("permissions", permissions);
    install(&env.at("bin"), "mytool", &mytool(&env.at("outside.log")));
    let path = path_with(&env.at("bin"));
    env.var("PATH", &path)
}

/// 沙箱啟用、其餘用預設值。
fn enabled(permissions: Value) -> Env {
    env(json!({"enabled": true}), permissions)
}

fn mode(name: &str) -> Value {
    json!({"defaultMode": name})
}

fn outside(command: &str) -> Value {
    json!({"command": command, PARAM: true})
}

fn plain(command: &str) -> Value {
    json!({"command": command})
}

fn run(env: &Env, input: Value) -> ToolResult {
    env.print(&[], vec![call("bash", input)]).result(0)
}

/// `outside.log` 是否有寫入；讀取後清除，供同一個環境的下一次執行使用。
fn written(env: &Env) -> bool {
    std::fs::remove_file(env.at("outside.log")).is_ok()
}

fn assert_outside(env: &Env, input: Value, case: &str) {
    let (text, is_error) = run(env, input);
    assert!(!is_error && written(env), "{case}：應在沙箱外執行：{text}");
}

/// 命令有執行，但寫不到工作目錄外。
fn assert_inside(env: &Env, input: Value, case: &str) {
    let (text, is_error) = run(env, input);
    assert!(is_error && !text.contains(REFUSED) && text.contains("outside.log"), "{case}：應在沙箱內執行：{text}");
    assert!(!written(env), "{case}");
}

fn assert_refused(env: &Env, input: Value, case: &str) {
    let (text, is_error) = run(env, input);
    assert!(is_error && text.contains(REFUSED), "{case}：應拒絕：{text}");
    assert!(!written(env), "{case}");
}

#[test]
fn each_mode_decides_whether_to_leave_the_sandbox() {
    if !bwrap_works() {
        return;
    }
    for name in ["default", "acceptEdits", "dontAsk"] {
        assert_refused(&enabled(mode(name)), outside("mytool x"), name);
    }
    // 沙箱內免詢問的設定不適用於沙箱外。
    let auto_allow = env(json!({"enabled": true, "autoAllowBashIfSandboxed": true}), json!({}));
    assert_refused(&auto_allow, outside("mytool x"), "autoAllowBashIfSandboxed");
    let bypass = enabled(mode("bypassPermissions"));
    assert_outside(&bypass, outside("mytool x"), "bypassPermissions");
    assert_inside(&bypass, plain("mytool x"), "對照：不帶參數");
}

#[test]
fn a_rule_for_the_command_allows_it_in_every_mode() {
    if !bwrap_works() {
        return;
    }
    for name in ["default", "acceptEdits", "plan", "dontAsk", "bypassPermissions", "auto"] {
        let env = enabled(json!({"defaultMode": name, "allow": ["Bash(mytool *)"]}));
        assert_outside(&env, outside("mytool x"), name);
    }
}

#[test]
fn rules_for_every_command_do_not_count() {
    if !bwrap_works() {
        return;
    }
    for rule in ["Bash", "Bash(*)", "Bash(**)", RULE] {
        assert_refused(&enabled(json!({"allow": [rule]})), outside("mytool x"), rule);
    }
    assert_inside(&enabled(json!({"allow": ["Bash"]})), plain("mytool x"), "對照：不帶參數時不詢問");
}

/// 工作目錄內的檔案指令與唯讀指令，要求在沙箱外執行時也要核准。
#[test]
fn commands_that_need_no_approval_inside_need_it_outside() {
    if !bwrap_works() {
        return;
    }
    let edits = enabled(mode("acceptEdits"));
    assert_refused(&edits, outside("touch a"), "touch");
    assert!(!edits.at("work/a").exists());
    assert!(!run(&edits, plain("touch a")).1 && edits.at("work/a").exists(), "對照：touch 不帶參數");

    let default = enabled(json!({}));
    assert_refused(&default, outside("ls"), "ls");
    assert!(!run(&default, plain("ls")).1, "對照：ls 不帶參數");
}

#[test]
fn turned_off_by_settings_the_parameter_has_no_effect() {
    if !bwrap_works() {
        return;
    }
    const KEY: &str = "allowUnsandboxedCommands";
    for (user, project) in [(Some(false), None), (Some(false), Some(true)), (None, Some(false))] {
        let mut sandbox = json!({"enabled": true});
        if let Some(value) = user {
            sandbox[KEY] = json!(value);
        }
        let env = env(sandbox, mode("bypassPermissions"));
        if let Some(value) = project {
            std::fs::create_dir_all(env.at("work/.claude")).unwrap();
            std::fs::write(env.at("work/.claude/settings.json"), json!({"sandbox": {KEY: value}}).to_string()).unwrap();
        }
        assert_inside(&env, outside("mytool x"), &format!("使用者 {user:?}、專案 {project:?}"));
    }
    let excluded = env(json!({"enabled": true, KEY: false, "excludedCommands": ["mytool *"]}), mode("bypassPermissions"));
    assert_outside(&excluded, outside("mytool x"), "excludedCommands 不受影響");
}

#[test]
fn ask_and_deny_rules_for_the_parameter_win_over_bypass() {
    if !bwrap_works() {
        return;
    }
    for kind in ["ask", "deny"] {
        let env = enabled(json!({"defaultMode": "bypassPermissions", "allow": ["Bash(mytool *)"], kind: [RULE]}));
        assert_refused(&env, outside("mytool x"), kind);
        assert_inside(&env, plain("mytool x"), "對照：規則不影響不帶參數的命令");
    }
}

/// 不需要真實的 `bwrap`：替身固定失敗。
#[test]
fn the_parameter_does_not_get_around_fail_if_unavailable() {
    let broken = "#!/bin/sh\necho 'bwrap: No permissions to create new namespace' >&2\nexit 1\n";
    for (strict, runs) in [(true, false), (false, true)] {
        let env = env(json!({"enabled": true, "failIfUnavailable": strict}), mode("bypassPermissions"));
        install(&env.at("bin"), "bwrap", broken);
        let (text, is_error) = run(&env, outside("mytool x"));
        assert_eq!(is_error, !runs, "{strict}：{text}");
        assert_eq!(text.contains("sandbox.failIfUnavailable"), strict, "{text}");
        assert_eq!(written(&env), runs, "{strict}");
    }
}

/// `-p` 結束時會停止背景命令，所以模型 stub 等到寫入後才結束回合。
#[test]
fn background_commands_follow_the_same_rules() {
    if !bwrap_works() {
        return;
    }
    let input = json!({"command": "mytool bg", PARAM: true, "run_in_background": true});
    let bypass = enabled(mode("bypassPermissions"));
    let (log, first) = (bypass.at("outside.log"), input.clone());
    bypass.print_with(&[], move |turn, _| {
        if turn == 0 {
            return Some(call("bash", first.clone()));
        }
        wait_for("背景命令寫入", || log.exists().then_some(()));
        None
    });
    assert!(written(&bypass));
    assert_refused(&enabled(json!({"allow": ["Bash"]})), input, "default");
}

/// 主會話啟動子代理，由子代理要求在沙箱外執行；回傳所有請求的文字。
fn from_subagent(env: &Env) -> String {
    let step = AtomicUsize::new(0);
    let run: Run = env.print_with(&[], move |_, _| -> Option<Call> {
        match step.fetch_add(1, Ordering::SeqCst) {
            0 => Some(call("Agent", json!({"description": "d", "prompt": "p", "subagent_type": "general-purpose"}))),
            1 => Some(call("bash", outside("mytool x"))),
            _ => None,
        }
    });
    Value::from(run.requests).to_string()
}

#[test]
fn subagents_follow_the_same_rules() {
    if !bwrap_works() {
        return;
    }
    let default = enabled(json!({"allow": ["Agent", "Bash"]}));
    let requests = from_subagent(&default);
    assert!(requests.contains(REFUSED), "{requests}");
    assert!(!written(&default));
    let bypass = enabled(mode("bypassPermissions"));
    from_subagent(&bypass);
    assert!(written(&bypass), "對照：子代理沒有執行");
}

/// hook 改寫後的參數同樣要核准。
#[test]
fn a_hook_that_adds_the_parameter_does_not_skip_approval() {
    if !bwrap_works() {
        return;
    }
    for (permissions, allowed) in [(json!({"allow": ["Bash"]}), false), (mode("bypassPermissions"), true)] {
        let env = enabled(permissions);
        let output = json!({"hookSpecificOutput": {"hookEventName": "PreToolUse", "updatedInput": outside("mytool x")}});
        std::fs::write(env.at("hook.json"), output.to_string()).unwrap();
        let hook = json!({"type": "command", "command": format!("cat '{}'", env.at("hook.json").display())});
        let env = env.setting("hooks", json!({"PreToolUse": [{"matcher": "Bash", "hooks": [hook]}]}));
        if allowed {
            assert_outside(&env, plain("mytool x"), "對照：bypassPermissions");
        } else {
            assert_refused(&env, plain("mytool x"), "default");
        }
    }
}

fn bash_definition(run: &Run) -> Value {
    let tools = run.requests[0]["tools"].as_array().expect("工具定義");
    tools.iter().find(|t| t["name"].as_str().is_some_and(|n| n.eq_ignore_ascii_case("bash"))).expect("Bash").clone()
}

/// 給模型的工具定義；續接會話後相同，提示快取才有效。
#[test]
fn the_model_is_told_when_the_parameter_works() {
    if !bwrap_works() {
        return;
    }
    for (sandbox, parameter, about) in [
        (json!({"enabled": true}), Some("Defaults to false"), "only when the user explicitly asks"),
        (json!({"enabled": true, "allowUnsandboxedCommands": false}), Some("Disabled by the settings"), "is disabled by the settings"),
        (json!({"enabled": false}), None, ""),
    ] {
        let env = env(sandbox.clone(), json!({}));
        let first = bash_definition(&env.print(&[], Vec::new()));
        let described = first["input_schema"]["properties"][PARAM]["description"].as_str();
        assert_eq!(described.is_some(), parameter.is_some(), "{sandbox}：{first}");
        assert!(described.unwrap_or_default().contains(parameter.unwrap_or_default()), "{sandbox}：{first}");
        let description = first["description"].as_str().unwrap();
        assert!(description.contains(about), "{sandbox}：{description}");
        assert_eq!(description.contains("sandbox"), parameter.is_some(), "{sandbox}：{description}");
        assert_eq!(bash_definition(&env.print(&["-c"], Vec::new())), first, "{sandbox}：續接會話");
    }
}

#[test]
fn without_the_sandbox_the_parameter_changes_nothing() {
    let off = json!({"enabled": false});
    let bypass = env(off.clone(), mode("bypassPermissions"));
    assert_outside(&bypass, outside("mytool x"), "bypassPermissions");
    assert_outside(&bypass, plain("mytool x"), "對照：不帶參數");
    let default = env(off, json!({}));
    let refused = run(&default, outside("mytool x"));
    assert!(refused.1 && !refused.0.contains(REFUSED), "{}", refused.0);
    assert_eq!(refused, run(&default, plain("mytool x")));
    assert!(!written(&default));
}

fn read_body(stream: &TcpStream) -> Option<Value> {
    let mut reader = BufReader::new(stream);
    let mut len = 0;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).ok()? == 0 || line == "\r\n" {
            break;
        }
        if let Some(value) = line.to_ascii_lowercase().strip_prefix("content-length:") {
            len = value.trim().parse().ok()?;
        }
    }
    let mut body = vec![0; len];
    reader.read_exact(&mut body).ok()?;
    serde_json::from_slice(&body).ok()
}

/// 模型要求執行一次 `mytool x`；分類器依 `allow` 回允許或 HTTP 500。回傳埠號與分類器收到的請求。
fn auto_stub(allow: bool) -> (u16, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let asked = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&asked);
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let request = read_body(&stream).unwrap_or_default().to_string();
            let classifying = request.contains("You are a permission classifier");
            let (content, stop) = if classifying {
                log.lock().unwrap().push(request);
                (json!({"type": "text", "text": "allow"}), "end_turn")
            } else if request.contains("tool_result") {
                (json!({"type": "text", "text": "DONE"}), "end_turn")
            } else {
                (json!({"type": "tool_use", "id": "t0", "name": "bash", "input": outside("mytool x")}), "tool_use")
            };
            let reply = json!({"id": "m", "type": "message", "role": "assistant", "model": "moda", "content": [content],
                               "stop_reason": stop, "usage": {"input_tokens": 1, "output_tokens": 1}})
            .to_string();
            let status = if classifying && !allow { "500 Internal Server Error" } else { "200 OK" };
            let _ = write!(
                stream,
                "HTTP/1.1 {status}\r\ncontent-type: application/json\r\nx-should-retry: false\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}",
                reply.len()
            );
        }
    });
    (port, asked)
}

#[test]
fn auto_mode_asks_the_classifier_about_leaving_the_sandbox() {
    if !bwrap_works() {
        return;
    }
    for allow in [true, false] {
        let env = enabled(mode("auto"));
        let (port, asked) = auto_stub(allow);
        let out = env.command(&["-p", "go"], port).stdin(Stdio::null()).output().unwrap();
        let asked = asked.lock().unwrap();
        assert!(!asked.is_empty() && asked[0].contains(PARAM), "{allow}：{asked:?}");
        assert_eq!(written(&env), allow, "{allow}：{}", String::from_utf8_lossy(&out.stderr));
    }
}

/// 每次都詢問：標題標明 `unsandboxed`，沒有「不再詢問」。
#[test]
fn the_menu_marks_the_command_and_asks_every_time() {
    if !bwrap_works() {
        return;
    }
    let sb = Sandbox::new();
    let log = sb.path("outside.log");
    install(&sb.path("bin"), "mytool", &mytool(&log));
    sb.settings(json!({"sandbox": {"enabled": true}}));
    let ask = |id: &str| Reply::Json(vec![json!({"type": "tool_use", "id": id, "name": "bash", "input": outside("mytool x")})]);
    let (_stub, port) = Stub::start(vec![ask("b0"), Reply::Json(vec![text("done0")]), ask("b1")]);
    let mut cmd = sb.command(port, &["--interactive"]);
    cmd.env("PATH", path_with(&sb.path("bin")));
    let mut term = Term::spawn(cmd, (100, 40));
    let runs = || std::fs::read_to_string(&log).map_or(0, |text| text.lines().count());
    let wait_menu = |term: &Term| {
        term.wait("核准選單", |s| {
            let lines = s.lines();
            let has = |text: &str| lines.iter().any(|l| l.contains(text));
            has("❯ 1. Yes") && has("2. No") && has("esc to cancel")
        });
        let lines = term.screen().lines();
        assert!(!lines.iter().any(|l| l.contains("don't ask again")), "{lines:?}");
    };

    term.send("go\r");
    wait_menu(&term);
    assert!(term.screen().lines().iter().any(|l| l == "Bash command · unsandboxed"), "{:?}", term.screen().lines());
    assert_eq!(runs(), 0);
    term.send("1");
    term.wait_done(1);
    assert_eq!(runs(), 1, "Yes 之後應執行");

    term.send("again\r");
    wait_menu(&term);
    assert_eq!(runs(), 1, "第二次核准前不得執行");
    term.send("2");
    term.wait("選單關閉", |s| !s.lines().iter().any(|l| l.contains("❯ 1. Yes")));
    assert_eq!(runs(), 1, "No 之後不得執行");
}
