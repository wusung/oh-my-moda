//! SA-348（REQ-311 批次 1b）：外掛 hook 的執行驗收。每條都以標記檔、環境檔、計數檔或模型請求內容判斷。
//! 模型：`print` 用 sa341 harness（第一次呼叫 Bash 建立標記檔，之後回覆 `reply-<n>`）；
//! 需要指定工具呼叫與讀取請求內容時用 `scripted`（d214 stub，依序回覆並保留請求）。
#![cfg(unix)]

#[allow(dead_code)]
#[path = "sa341_hook_type_warnings/harness.rs"]
mod harness;
#[allow(dead_code)]
#[path = "d201_hook_events/run.rs"]
mod run;

use harness::Env;
use run::{Out, print};
use serde_json::{Value, json};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

/// 建立外掛目錄 `env/<dir>`，manifest 名稱為 `name`；`hooks` 寫入 hooks/hooks.json。
fn plugin(env: &Env, dir: &str, name: &str, hooks: Option<Value>) -> PathBuf {
    let root = env.path(dir);
    std::fs::create_dir_all(root.join(".claude-plugin")).unwrap();
    std::fs::write(root.join(".claude-plugin/plugin.json"), json!({"name": name}).to_string()).unwrap();
    if let Some(hooks) = hooks {
        std::fs::create_dir_all(root.join("hooks")).unwrap();
        std::fs::write(root.join("hooks/hooks.json"), hooks.to_string()).unwrap();
    }
    root
}

/// 寫入 `root/<file>`；`exec` 為真時設定執行權限。
fn script(root: &Path, file: &str, body: &str, exec: bool) {
    let path = root.join(file);
    std::fs::write(&path, body).unwrap();
    let mode = if exec { 0o755 } else { 0o644 };
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).unwrap();
}

/// `event` 下一個 command hook。
fn command_hook(event: &str, command: &str) -> Value {
    json!({"hooks": {event: [{"hooks": [{"type": "command", "command": command}]}]}})
}

/// 模型回覆：一則工具呼叫（Bash）或文字結束。
fn bash(id: &str, command: &str) -> Value {
    message(json!([{"type": "tool_use", "id": id, "name": "bash", "input": {"command": command}}]), "tool_use")
}
fn say(text: &str) -> Value {
    message(json!([{"type": "text", "text": text}]), "end_turn")
}
fn message(content: Value, stop: &str) -> Value {
    json!({"id": "msg", "type": "message", "role": "assistant", "model": "mock", "content": content,
        "stop_reason": stop, "usage": {"input_tokens": 1, "output_tokens": 1}})
}

/// 依序回覆 `replies` 的模型；回傳 `-p` 輸出與收到的請求。
fn scripted(env: &Env, vars: &[(&str, &str)], args: &[&str], replies: Vec<Value>) -> (Out, Vec<Value>) {
    let (requests, port) = crate::sa348_model::start(replies);
    let url = format!("http://127.0.0.1:{port}");
    let mut all: Vec<(&str, &str)> = vars.to_vec();
    all.push(("OMMD_BASE_URL", url.as_str()));
    let out = print(env, &all, args);
    let seen = requests.lock().unwrap().clone();
    (out, seen)
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_default()
}

/// E1（AC-311-02）：`.zip` 外掛的 PreToolUse 執行並擋下 Bash。
#[test]
fn e1_zip_plugin_pretooluse_runs_and_blocks() {
    let env = Env::new();
    let flag = env.path("f-zip");
    let hooks = command_hook("PreToolUse", &format!("touch {}; exit 2", flag.display()));
    let zip_path = env.path("e1zip.zip");
    let file = std::fs::File::create(&zip_path).unwrap();
    let mut zw = zip::ZipWriter::new(file);
    let opts = zip::write::SimpleFileOptions::default();
    use std::io::Write;
    zw.start_file("hooks/hooks.json", opts).unwrap();
    zw.write_all(hooks.to_string().as_bytes()).unwrap();
    zw.finish().unwrap();
    let got = print(&env, &[], &["--plugin-dir", zip_path.to_str().unwrap()]);
    assert_eq!(got.code, Some(0), "{}", got.stderr);
    assert!(flag.exists(), "zip 外掛的 hook 應執行：{}", got.stderr);
    assert!(!got.ran, "exit 2 應擋下 Bash");
}

/// E2（AC-311-05、06）：shell 寫法以 `"${CLAUDE_PLUGIN_ROOT}"/run.sh` 執行腳本；名稱含空白、`$(touch evil)`、
/// 單引號與雙引號。腳本確實執行，三個變數正確，工作目錄是專案目錄，且沒有任何注入。
#[test]
fn e2_shell_form_runs_script_with_variables_and_no_injection() {
    let env = Env::new();
    let out_file = env.path("e2-out");
    let root = plugin(
        &env,
        "e2 $(touch evil) 'q' \"dq\"",
        "sa348 space",
        Some(command_hook("Stop", r#""${CLAUDE_PLUGIN_ROOT}"/run.sh"#)),
    );
    let root = root.canonicalize().unwrap();
    script(
        &root,
        "run.sh",
        &format!(
            "#!/bin/sh\npwd > '{out}'\nprintf '%s\\n' \"$CLAUDE_PLUGIN_ROOT\" \"$CLAUDE_PLUGIN_DATA\" \"$CLAUDE_PROJECT_DIR\" >> '{out}'\n",
            out = out_file.display()
        ),
        true,
    );
    let got = print(&env, &[], &["--plugin-dir", root.to_str().unwrap()]);
    assert_eq!(got.code, Some(0), "{}", got.stderr);
    let dump = read(&out_file);
    let lines: Vec<&str> = dump.lines().collect();
    assert_eq!(lines.len(), 4, "腳本應確實執行：{dump}");
    assert_eq!(lines[0], env.path("work").to_str().unwrap(), "hook 的工作目錄應是專案目錄");
    assert_eq!(lines[1], root.to_str().unwrap(), "CLAUDE_PLUGIN_ROOT");
    let data = env.path("home/.ommd/plugins/data/sa348-space-inline");
    assert_eq!(lines[2], data.to_str().unwrap(), "CLAUDE_PLUGIN_DATA");
    assert_eq!(lines[3], env.path("work").to_str().unwrap(), "CLAUDE_PROJECT_DIR");
    assert!(!env.path("work/evil").exists(), "工作目錄不可產生 evil");
    assert!(!root.join("evil").exists(), "外掛目錄不可產生 evil");
    assert_eq!(std::fs::metadata(&data).unwrap().permissions().mode() & 0o777, 0o700, "資料目錄權限");
}

/// E2（args 寫法）：`command` 與 `args` 中的三個變數都代換，腳本執行；名稱含 `$(touch evil)`，沒有注入。
#[test]
fn e2_args_form_substitutes_three_variables() {
    let env = Env::new();
    let out_file = env.path("e2-args-out");
    let hooks = json!({"hooks": {"Stop": [{"hooks": [{
        "type": "command",
        "command": "${CLAUDE_PLUGIN_ROOT}/run.sh",
        "args": ["${CLAUDE_PLUGIN_DATA}", "${CLAUDE_PROJECT_DIR}"]
    }]}]}});
    let root = plugin(&env, "e2-args $(touch evil)", "e2-args", Some(hooks)).canonicalize().unwrap();
    script(
        &root,
        "run.sh",
        &format!("#!/bin/sh\nprintf '%s\\n' \"$1\" \"$2\" \"$CLAUDE_PLUGIN_ROOT\" > '{}'\n", out_file.display()),
        true,
    );
    let got = print(&env, &[], &["--plugin-dir", root.to_str().unwrap()]);
    assert_eq!(got.code, Some(0), "{}", got.stderr);
    let lines: Vec<String> = read(&out_file).lines().map(str::to_string).collect();
    assert_eq!(lines.len(), 3, "腳本應確實執行：{lines:?}");
    assert_eq!(lines[0], env.path("home/.ommd/plugins/data/e2-args-inline").to_str().unwrap());
    assert_eq!(lines[1], env.path("work").to_str().unwrap());
    assert_eq!(lines[2], root.to_str().unwrap());
    assert!(!env.path("work/evil").exists() && !root.join("evil").exists(), "沒有注入");
}

/// E3（AC-311-09）：exit 2 的理由為 `PreToolUse:Bash hook error: [<命令>]: <stderr>`，空一行後標明外掛；
/// 理由實際送進模型（第二個請求的 tool_result）。
#[test]
fn e3_exit2_reason_reaches_the_model_with_plugin_line() {
    let env = Env::new();
    let flag = env.path("f-e3");
    let hooks = command_hook("PreToolUse", &format!("echo 'no rm here' >&2; touch {}; exit 2", flag.display()));
    let root = plugin(&env, "e3-guard", "g", Some(hooks));
    let (got, requests) = scripted(&env, &[], &["--plugin-dir", root.to_str().unwrap()], vec![bash("t1", "touch x"), say("done")]);
    assert_eq!(got.code, Some(0), "{}", got.stderr);
    assert!(flag.exists(), "hook 應執行");
    assert!(requests.len() >= 2, "應有第二個請求（tool_result）");
    let sent = requests[1].to_string();
    assert!(sent.contains("PreToolUse:Bash hook error:"), "{sent}");
    assert!(sent.contains("no rm here"), "{sent}");
    assert!(sent.contains("This hook comes from the g plugin."), "{sent}");
}

/// E3（裁決與來源）：設定檔 `allow` ＋ 外掛 `deny` 擋下；設定檔 `deny` ＋ 外掛 `allow` 也擋下。
#[test]
fn e3_settings_and_plugin_decisions_merge_to_the_strictest() {
    let allow = r#"printf '%s' '{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"allow"}}'"#;
    let plugin_allow = r#"printf '%s' '{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"allow"}}'"#;

    // 設定檔 allow、外掛 deny（exit 2）。
    let env = Env::new();
    env.user(&command_hook("PreToolUse", allow));
    let flag = env.path("f-deny");
    let root = plugin(&env, "e3-deny", "d", Some(command_hook("PreToolUse", &format!("touch {}; exit 2", flag.display()))));
    let got = print(&env, &[], &["--plugin-dir", root.to_str().unwrap()]);
    assert!(flag.exists(), "外掛 hook 應執行：{}", got.stderr);
    assert!(!got.ran, "設定檔 allow 不可覆蓋外掛 deny");

    // 設定檔 deny（exit 2）、外掛 allow。
    let env = Env::new();
    env.user(&command_hook("PreToolUse", "exit 2"));
    let flag = env.path("f-allow");
    let root = plugin(
        &env,
        "e3-allow",
        "a",
        Some(command_hook("PreToolUse", &format!("touch {}; {plugin_allow}", flag.display()))),
    );
    let got = print(&env, &[], &["--plugin-dir", root.to_str().unwrap()]);
    assert!(flag.exists(), "外掛 hook 應執行：{}", got.stderr);
    assert!(!got.ran, "外掛 allow 不可覆蓋設定檔 deny");
}

/// E3（同一命令）：設定檔與外掛有相同命令時各執行一次（計數檔兩行）。
#[test]
fn e3_same_command_in_settings_and_plugin_runs_twice() {
    let env = Env::new();
    let counter = env.path("counter");
    let cmd = format!("echo x >> {}", counter.display());
    env.user(&command_hook("PreToolUse", &cmd));
    let root = plugin(&env, "e3-dup", "dup", Some(command_hook("PreToolUse", &cmd)));
    let got = print(&env, &[], &["--plugin-dir", root.to_str().unwrap()]);
    assert_eq!(got.code, Some(0), "{}", got.stderr);
    assert_eq!(read(&counter).lines().count(), 2, "設定檔與外掛各執行一次");
}

/// E4（AC-311-13，預設）：腳本沒有執行權限（126）只顯示失敗，Bash 照常執行；`onFailure: "block"` 則擋下。
#[test]
fn e4_no_exec_permission_is_a_failure() {
    let env = Env::new();
    let root = plugin(&env, "e4-noexec", "e4n", Some(command_hook("PreToolUse", r#""${CLAUDE_PLUGIN_ROOT}"/run.sh"#)));
    script(&root, "run.sh", "#!/bin/sh\nexit 0\n", false);
    let (got, requests) = scripted(&env, &[], &["--plugin-dir", root.to_str().unwrap()], vec![bash("t1", "touch e4-ran"), say("done")]);
    assert_eq!(got.code, Some(0), "{}", got.stderr);
    assert!(env.path("work/e4-ran").exists(), "Bash 應照常執行：{}", got.stderr);
    // -p 不顯示非阻擋的 hook 失敗（D-075）；畫面上的失敗訊息由 sa348_pty.rs 驗證。
    assert!(requests.len() >= 2 && !requests[1].to_string().contains("hook error"), "非阻擋失敗不應送進模型");

    let hooks = json!({"hooks": {"PreToolUse": [{"hooks": [{"type": "command", "command": r#""${CLAUDE_PLUGIN_ROOT}"/run.sh"#, "onFailure": "block"}]}]}});
    let root = plugin(&env, "e4-noexec-block", "e4b", Some(hooks));
    script(&root, "run.sh", "#!/bin/sh\nexit 0\n", false);
    let (got, requests) = scripted(&env, &[], &["--plugin-dir", root.to_str().unwrap()], vec![bash("t1", "touch e4-blocked"), say("done")]);
    assert_eq!(got.code, Some(0), "{}", got.stderr);
    assert!(!env.path("work/e4-blocked").exists(), "onFailure block 應擋下 Bash");
    assert!(requests.len() >= 2 && requests[1].to_string().contains("hook error"), "阻擋理由應送進模型");
}

/// E4（AC-311-13，裁決 6）：會話中移走外掛目錄。第一個 Bash 移走目錄；第二個 Bash 觸發 hook 失敗。
/// 預設：第二個 Bash 照常執行，並顯示「外掛目錄不存在」；`onFailure: "block"`：第二個 Bash 被擋下。
#[test]
fn e4_plugin_directory_removed_mid_session() {
    for (block, label) in [(false, "soft"), (true, "block")] {
        let env = Env::new();
        let on_failure = if block { json!("block") } else { json!("continue") };
        let hooks = json!({"hooks": {"PreToolUse": [{"hooks": [{"type": "command", "command": "exit 0", "onFailure": on_failure}]}]}});
        let root = plugin(&env, &format!("e4-moved-{label}"), &format!("e4m-{label}"), Some(hooks));
        let moved = env.path(&format!("e4-moved-{label}.gone"));
        let mv = format!("mv {} {}", root.display(), moved.display());
        let (got, requests) = scripted(
            &env,
            &[],
            &["--plugin-dir", root.to_str().unwrap()],
            vec![bash("t1", &mv), bash("t2", "touch e4-second"), say("done")],
        );
        assert_eq!(got.code, Some(0), "{label}: {}", got.stderr);
        let second = env.path("work/e4-second").exists();
        if block {
            assert!(!second, "{label}：目錄不存在且 onFailure block 應擋下第二個 Bash");
            assert!(requests.len() >= 3 && requests[2].to_string().contains("Plugin directory does not exist"), "{label}：理由應送進模型");
        } else {
            assert!(second, "{label}：非阻擋失敗時第二個 Bash 應執行：{}", got.stderr);
            // -p 不顯示非阻擋失敗（D-075），也不送進模型；畫面上的訊息由 sa348_pty.rs 驗證。
            assert!(requests.len() >= 3 && !requests[2].to_string().contains("Plugin directory does not exist"), "{label}：非阻擋失敗不應送進模型");
        }
    }
}

/// E5（FR-311-19、裁決 2）：對照組（沒有限制）外掛 hook 會執行並擋下；`--bare`、`--safe-mode`、`disableAllHooks`、
/// `allowManagedHooksOnly` 四種情況：會話正常跑完（stdout 含 `reply-2`），hook 不執行，不建立資料目錄，
/// 也不顯示升級告知、不寫回登錄檔（已安裝外掛）。
#[test]
fn e5_policy_cases_complete_without_running_hooks() {
    // (名稱, 額外參數, 設定, 是否為對照組, 管理設定檔內容)
    let cases: Vec<(&str, Vec<&str>, Option<Value>, bool, Option<Value>)> = vec![
        ("control", vec![], None, true, None),
        ("bare", vec!["--bare"], None, false, None),
        ("safe-mode", vec!["--safe-mode"], None, false, None),
        ("disable-all", vec![], Some(json!({"disableAllHooks": true})), false, None),
        ("managed-only", vec![], None, false, Some(json!({"allowManagedHooksOnly": true}))),
    ];
    for (label, extra, user, control, managed) in cases {
        let env = Env::new();
        let flag = env.path("f-e5");
        let dir = plugin(&env, &format!("e5-{label}"), &format!("e5-{label}"), Some(command_hook("PreToolUse", &format!("touch {}; exit 2", flag.display()))));
        // 已安裝外掛（沒有 hooks_notified）：用來檢查升級告知與寫回。
        let inst = plugin(&env, &format!("e5-inst-{label}"), &format!("e5i-{label}"), Some(command_hook("Stop", "true")));
        std::fs::create_dir_all(env.path("home/.ommd/plugins")).unwrap();
        env.put(
            "home/.ommd/plugins/registry.json",
            &json!({"plugins": [{"name": format!("e5i-{label}"), "version": "", "enabled": true, "source": "default",
                "installed_at": "0", "path": inst.to_str().unwrap()}]}),
        );
        if let Some(user) = user {
            env.user(&user);
        }
        let managed_path = managed.map(|m| {
            let p = env.path("managed.json");
            std::fs::write(&p, m.to_string()).unwrap();
            p.to_str().unwrap().to_string()
        });
        let mut vars: Vec<(&str, &str)> = Vec::new();
        if let Some(p) = managed_path.as_deref() {
            vars.push(("OMMD_MANAGED_SETTINGS_FILE", p));
        }
        let mut args: Vec<&str> = vec!["--plugin-dir", dir.to_str().unwrap()];
        args.extend(extra);
        let got = print(&env, &vars, &args);
        assert_eq!(got.code, Some(0), "{label}: {}", got.stderr);
        assert!(got.stdout.contains("reply-2"), "{label}：會話應正常跑完：{}{}", got.stdout, got.stderr);
        let data = env.path(&format!("home/.ommd/plugins/data/e5-{label}-inline"));
        if control {
            assert!(flag.exists() && !got.ran, "對照組：外掛 hook 應執行並擋下 Bash：{}", got.stderr);
            assert!(data.is_dir(), "對照組應建立資料目錄");
            assert_eq!(got.stderr.matches("附有 hook").count(), 1, "對照組應顯示一次升級告知：{}", got.stderr);
        } else {
            assert!(!flag.exists(), "{label}：外掛 hook 不可執行：{}", got.stderr);
            assert!(!data.exists(), "{label}：不可建立資料目錄");
            assert_eq!(got.stderr.matches("附有 hook").count(), 0, "{label}：不可顯示升級告知：{}", got.stderr);
            let reg: Value = serde_json::from_str(&read(&env.path("home/.ommd/plugins/registry.json"))).unwrap();
            assert!(reg["plugins"][0].get("hooks_notified").is_none(), "{label}：不可寫回登錄檔");
        }
    }
}

/// E7（AC-311-19）：hook 的環境不含任何金鑰（OMMD_AUTH_TOKEN、OMMD_API_KEY、MODA_API_KEY、ANTHROPIC_API_KEY，各用不同假值）。
#[test]
fn e7_hook_environment_has_no_credentials() {
    let env = Env::new();
    let out_file = env.path("env-secret");
    let root = plugin(&env, "e7", "e7", Some(command_hook("Stop", &format!("env > {}", out_file.display()))));
    let vars = [
        ("OMMD_AUTH_TOKEN", "E7-FAKE-AUTH"),
        ("OMMD_API_KEY", "E7-FAKE-OMMD"),
        ("MODA_API_KEY", "E7-FAKE-MODA"),
        ("ANTHROPIC_API_KEY", "E7-FAKE-ANTH"),
    ];
    let got = print(&env, &vars, &["--plugin-dir", root.to_str().unwrap()]);
    assert_eq!(got.code, Some(0), "{}", got.stderr);
    let dump = read(&out_file);
    assert!(dump.contains("CLAUDE_PLUGIN_ROOT="), "hook 應執行：{dump}");
    for secret in ["E7-FAKE-AUTH", "E7-FAKE-OMMD", "E7-FAKE-MODA", "E7-FAKE-ANTH"] {
        assert!(!dump.contains(secret), "金鑰不可傳給 hook：{secret}");
    }
}

/// E7（裁決 13、FR-311「HTTP」）：http hook 的網址不在允許清單時不送出請求（計數 0）；允許時送出 1 個（對照組）。
#[test]
fn e7_http_hook_respects_the_allowlist() {
    use std::io::{Read, Write};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    let hits = Arc::new(AtomicUsize::new(0));
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let counter = hits.clone();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let mut buf = [0u8; 8192];
            let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(2)));
            let _ = stream.read(&mut buf);
            counter.fetch_add(1, Ordering::SeqCst);
            let _ = stream.write_all(b"HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}");
        }
    });
    let url = format!("http://127.0.0.1:{port}/hook");
    let hooks = json!({"hooks": {"PreToolUse": [{"matcher": "Bash", "hooks": [{"type": "http", "url": url}]}]}});

    // 不在允許清單：不送出（清單非空但不含此網址；未設定＝不限制）。
    let env = Env::new();
    env.user(&json!({"allowedHttpHookUrls": ["http://127.0.0.1:1/not-this-one"]}));
    let root = plugin(&env, "e7-http-deny", "e7hd", Some(hooks.clone()));
    let before = hits.load(Ordering::SeqCst);
    let got = print(&env, &[], &["--plugin-dir", root.to_str().unwrap()]);
    assert_eq!(got.code, Some(0), "{}", got.stderr);
    assert_eq!(hits.load(Ordering::SeqCst) - before, 0, "不在清單時不可送出請求：{}", got.stderr);

    // 對照組：加入允許清單後送出 1 個。
    let env = Env::new();
    env.user(&json!({"allowedHttpHookUrls": [url.clone()]}));
    let root = plugin(&env, "e7-http-allow", "e7ha", Some(hooks));
    let before = hits.load(Ordering::SeqCst);
    let got = print(&env, &[], &["--plugin-dir", root.to_str().unwrap()]);
    assert_eq!(got.code, Some(0), "{}", got.stderr);
    assert_eq!(hits.load(Ordering::SeqCst) - before, 1, "允許時應送出 1 個請求：{}", got.stderr);
}

/// E12（FR-311-10、裁決 5）：`${user_config.KEY}` 的 hook 不執行。預設非阻擋：Bash 照常執行，失敗內容不送進模型；
/// `onFailure: "block"`：Bash 被擋下，擋下理由（送進模型）含 `user_config`。畫面上的說明由 sa348_pty.rs 驗證。
#[test]
fn e12_user_config_placeholder_is_not_run() {
    let env = Env::new();
    let flag = env.path("f-user-config");
    let soft = plugin(
        &env,
        "e12-soft",
        "e12-soft",
        Some(command_hook("PreToolUse", &format!("touch {}; echo ${{user_config.token}}; exit 2", flag.display()))),
    );
    let (got, requests) = scripted(&env, &[], &["--plugin-dir", soft.to_str().unwrap()], vec![bash("t1", "touch e12-ran"), say("done")]);
    assert_eq!(got.code, Some(0), "{}", got.stderr);
    assert!(!flag.exists(), "含 ${{user_config.}} 的 hook 不可執行：{}", got.stderr);
    assert!(env.path("work/e12-ran").exists(), "失敗預設非阻擋，Bash 應執行：{}", got.stderr);
    assert!(requests.len() >= 2 && !requests[1].to_string().contains("user_config"), "非阻擋失敗不送進模型");

    let env = Env::new();
    let hard_flag = env.path("f-user-config-block");
    let hooks = json!({"hooks": {"PreToolUse": [{"hooks": [{"type": "command",
        "command": format!("touch {}; echo ${{user_config.token}}", hard_flag.display()), "onFailure": "block"}]}]}});
    let hard = plugin(&env, "e12-block", "e12-block", Some(hooks));
    let (got, requests) = scripted(&env, &[], &["--plugin-dir", hard.to_str().unwrap()], vec![bash("t1", "touch e12-blocked"), say("done")]);
    assert_eq!(got.code, Some(0), "{}", got.stderr);
    assert!(!hard_flag.exists(), "block 也不可執行 hook：{}", got.stderr);
    assert!(!env.path("work/e12-blocked").exists(), "onFailure block 應擋下 Bash");
    assert!(requests.len() >= 2 && requests[1].to_string().contains("user_config"), "擋下理由應含 user_config 並送進模型：{}", requests[1]);
}
