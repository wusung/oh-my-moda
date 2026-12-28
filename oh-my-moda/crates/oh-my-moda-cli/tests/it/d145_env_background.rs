//! D-145 範圍 7、11：背景工作階段、`respawn`、`attach` 重複套用設定檔 `env` 的結果。
//!
//! worker 的環境由 stdio MCP 伺服器寫出（在模型請求之前啟動）；stub 收到 `SLOW` 時不回應，讓行程維持執行中。
#![cfg(unix)]

use crate::d114_support::pty::Pty;
use crate::d114_support::{alive, wait_for, SLOW};
use crate::d235_support::Repos;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use crate::d114_support;
use crate::d235_support;

const USER: &str = "home/.ommd/settings.json";
const PROXY_FORMAT: &str = "http://proxy.example.com:8080";

const FAKE_MCP: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../oh-my-moda-mcp/tests/fixtures/fake_mcp_server.py");

/// 寫入使用者設定的 `env`，以及啟動時寫出環境的 MCP 伺服器。
fn user_env(repos: &Repos, env: Value) {
    let file = repos.str("worker.env");
    let command = format!("env -0 > '{file}.tmp'; mv '{file}.tmp' '{file}'; exec python3 -I '{FAKE_MCP}'");
    let server = json!({"type": "stdio", "command": "sh", "args": ["-c", command], "approved": true});
    repos.write("home/.claude.json", &json!({"mcpServers": {"dump": server}}).to_string());
    repos.write(USER, &json!({ "env": env }).to_string());
}

/// 等 worker 的 MCP 伺服器寫出環境，讀取後刪除。
#[track_caller]
fn worker_env(repos: &Repos) -> BTreeMap<String, String> {
    let file = repos.path("worker.env");
    wait_for("worker 的 MCP 伺服器", || file.exists());
    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::remove_file(&file).unwrap();
    text.split('\0').filter_map(|e| e.split_once('=')).map(|(k, v)| (k.into(), v.into())).collect()
}

#[track_caller]
fn respawn(repos: &Repos, id: &str) {
    let run = repos.run(&["respawn", id]);
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
}

fn get<'a>(env: &'a BTreeMap<String, String>, name: &str) -> Option<&'a str> {
    env.get(name).map(String::as_str)
}

/// 重複套用：改值生效；從設定檔刪除的變數不殘留，並還原 shell 的值。
#[test]
fn respawn_reapplies_the_current_settings() {
    let mut repos = Repos::new();
    repos.0.env("T_S", "shell");
    user_env(&repos, json!({"T_S": "set", "T_D": "old", "T_C": "old"}));
    let id = repos.background(&["--trust-workspace", SLOW]);
    let env = worker_env(&repos);
    assert_eq!((get(&env, "T_S"), get(&env, "T_D"), get(&env, "T_C")), (Some("set"), Some("old"), Some("old")));

    user_env(&repos, json!({"T_C": "new"}));
    respawn(&repos, &id);
    let env = worker_env(&repos);
    assert_eq!((get(&env, "T_S"), get(&env, "T_D"), get(&env, "T_C")), (Some("shell"), None, Some("new")));
}

/// `respawn` 本身載入使用者層，但工作階段以 `--setting-sources project` 啟動。
#[test]
fn respawn_keeps_the_setting_sources_of_the_session() {
    let mut repos = Repos::new();
    repos.0.env("T_S", "shell");
    user_env(&repos, json!({"T_S": "user", "T_U": "user"}));
    repos.write("custom.json", &json!({"env": {"T_F": "custom"}}).to_string());
    let custom = repos.str("custom.json");
    let id = repos.background(&["--setting-sources", "project", "--settings", &custom, "--trust-workspace", SLOW]);
    for round in ["啟動", "respawn"] {
        let env = worker_env(&repos);
        assert_eq!((get(&env, "T_S"), get(&env, "T_U"), get(&env, "T_F")), (Some("shell"), None, Some("custom")), "{round}");
        if round == "啟動" {
            respawn(&repos, &id);
        }
    }
}

/// 快照是真正的啟動環境：規則 `${T}` 展開成 shell 的值，經 `respawn` 之後也一樣（E4）。
#[test]
fn mcp_rules_use_the_launch_environment_after_respawn() {
    let mut repos = Repos::new();
    repos.0.env("T", "shell");
    user_env(&repos, json!({"T": "file"}));
    let touch = |name: &str| format!("touch '{}/{name}'", repos.str("marks"));
    repos.write("managed.json", &json!({"deniedMcpServers": [{"serverCommand": ["sh", "-c", touch("${T}")]}]}).to_string());
    let server = |name: &str| json!({"command": "sh", "args": ["-c", touch(name)]});
    repos.write("mcp.json", &json!({"mcpServers": {"a": server("shell"), "b": server("${T}")}}).to_string());
    let mcp = repos.str("mcp.json");
    let id = repos.background(&["--mcp-config", &mcp, "--trust-workspace", SLOW]);
    let mut requests = 0;
    for round in ["啟動", "respawn"] {
        requests = repos.wait_slow_requests(round, requests); // 伺服器在模型請求之前啟動
        assert_eq!(repos.marks(), ["file"], "{round}");
        repos.clear_marks();
        if round == "啟動" {
            respawn(&repos, &id);
        }
    }
}

/// 範圍 8：背景紀錄的目錄寫在設定檔；daemon、worker 與 `respawn` 使用同一份紀錄。
#[test]
fn background_store_from_settings() {
    let repos = Repos::new();
    let dir = repos.path("bgstore");
    user_env(&repos, json!({"OMMD_BACKGROUND_SESSIONS_DIR": dir}));
    let records = || -> Vec<Value> {
        let entries = std::fs::read_dir(&dir).into_iter().flatten().flatten().map(|e| e.path());
        let json = entries.filter(|p| p.extension().is_some_and(|e| e == "json"));
        json.filter_map(|p| serde_json::from_str(&std::fs::read_to_string(p).ok()?).ok()).collect()
    };
    let started = repos.run(&["--background", SLOW]);
    assert_eq!(started.code, Some(0), "{}{}", started.stdout, started.stderr);
    let _guard = KillGroups(&records);
    wait_for("worker 記下對話", || records().iter().any(|r| r["conversation_id"].is_string()));
    assert!(repos.records().is_empty(), "預設目錄不應有紀錄");
    assert_eq!(records()[0]["trust"]["level"], "exact");
    let env = worker_env(&repos);
    assert!(!env.contains_key("OMMD_BG_STORE") && !env.contains_key("OMMD_BG_WORKER"));

    let (id, pid) = (records()[0]["short_id"].as_str().unwrap().to_string(), records()[0]["pid"].clone());
    respawn(&repos, &id);
    worker_env(&repos);
    assert_eq!(records().len(), 1, "沿用同一份紀錄");
    assert_ne!(records()[0]["pid"], pid);
}

struct KillGroups<'a>(&'a dyn Fn() -> Vec<Value>);

impl Drop for KillGroups<'_> {
    fn drop(&mut self) {
        for record in (self.0)() {
            if let Some(pgid) = record["pgid"].as_i64().filter(|_| record["exit_code"].is_null()) {
                // SAFETY: 只對本測試建立、尚未結束的背景行程群組送訊號。
                unsafe { libc::killpg(pgid as i32, libc::SIGKILL) };
            }
        }
    }
}

/// `attach` 啟動的互動行程同樣重新套用：已刪除的變數不殘留。
#[test]
fn attach_reapplies_the_current_settings() {
    let mut repos = Repos::new();
    repos.0.env("T_S", "shell");
    user_env(&repos, json!({"T_S": "set", "T_D": "old"}));
    let id = repos.background(&["--trust-workspace", "hi"]);
    wait_for("背景工作結束", || !repos.record(&id)["exit_code"].is_null());
    worker_env(&repos);
    user_env(&repos, json!({"T_N": "new"}));
    let _pty = Pty::start(&repos, &["attach", &id]); // 結束時終止並回收
    let env = worker_env(&repos);
    assert_eq!((get(&env, "T_S"), get(&env, "T_D"), get(&env, "T_N")), (Some("shell"), None, Some("new")));
}

// ---- 範圍 11 ----

fn bad_proxy() -> Value {
    json!({"env": {"HTTPS_PROXY": "http://fakeuser:fakepass@127.0.0.1:1x"}})
}

/// 舊行程保留；訊息寫出變數與檔案，不含值。
#[track_caller]
fn assert_kept(repos: &Repos, id: &str, file: Option<&str>) {
    let (pid, record, hits) = (repos.pid(id), repos.record(id), repos.hits());
    for args in [&["respawn", id][..], &["respawn", "--all"]] {
        let run = repos.run(args);
        assert_eq!(run.code, Some(1), "{args:?}：{}{}", run.stdout, run.stderr);
        assert!(run.stderr.contains("HTTPS_PROXY") && run.stderr.contains(PROXY_FORMAT), "{args:?}：{}", run.stderr);
        assert!(file.is_none_or(|f| run.stderr.contains(f)), "{args:?}：{}", run.stderr);
        assert!(!run.stderr.contains("fakepass"), "{}", run.stderr);
        assert!(alive(pid), "{args:?}：舊行程應繼續執行");
        assert_eq!((repos.record(id), repos.hits()), (record.clone(), hits), "{args:?}");
    }
}

/// `--settings` 檔的代理無效：終止舊行程之前報錯；改好之後可以重啟。
#[test]
fn respawn_checks_the_proxy_of_the_session_settings() {
    let repos = Repos::new();
    repos.write("proj/custom.json", "{}");
    let id = repos.background(&["--settings", "custom.json", "--trust-workspace", SLOW]); // 相對於啟動目錄
    repos.wait_slow_requests("舊行程送出請求", 0);
    repos.write("proj/custom.json", &bad_proxy().to_string());
    assert_kept(&repos, &id, Some("custom.json"));
    let old = repos.pid(&id);
    repos.write("proj/custom.json", "{}");
    respawn(&repos, &id);
    assert_ne!(repos.pid(&id), old);
}

/// 行內 JSON：紀錄的命令內就是無效的代理。
#[test]
fn respawn_checks_inline_settings() {
    let repos = Repos::new();
    let id = repos.background(&["--settings", r#"{"env":{}}"#, "--trust-workspace", SLOW]);
    repos.wait_slow_requests("舊行程送出請求", 0);
    repos.edit_record(&id, |record| {
        let argv = record["argv"].as_array_mut().unwrap();
        let at = argv.iter().position(|a| a == r#"{"env":{}}"#).unwrap();
        argv[at] = json!(bad_proxy().to_string());
    });
    assert_kept(&repos, &id, None);
}

/// managed 的有效值蓋過 `--settings` 的無效值時可以重啟。
#[test]
fn respawn_uses_the_merged_value() {
    let repos = Repos::new();
    repos.write("custom.json", "{}");
    let custom = repos.str("custom.json");
    let id = repos.background(&["--settings", &custom, "--trust-workspace", SLOW]);
    repos.wait_slow_requests("舊行程送出請求", 0);
    repos.write("custom.json", &bad_proxy().to_string());
    repos.write("managed.json", r#"{"env":{"HTTPS_PROXY":""}}"#);
    respawn(&repos, &id);
}
