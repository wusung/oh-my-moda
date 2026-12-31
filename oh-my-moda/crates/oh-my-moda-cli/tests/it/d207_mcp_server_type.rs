//! D-207：MCP 伺服器同時有 `command` 與 `url` 時，啟動、政策、核准畫面、健康檢查與顯示
//! 用同一個判定：有 `type` 依 `type`，沒有時有 `command` 為 stdio，否則為遠端。
#![cfg(unix)]

use crate::d151_support::{http, initializes, stdio, Model, Remote, Run, Sandbox};
use crate::d184_support::Tui;
use serde_json::{json, Value};
use crate::d151_support;
use crate::d184_support;

/// (伺服器名稱兼標記檔名稱, `type`, 實際類型)
const KINDS: [(&str, Option<&str>, &str); 3] =
    [("untyped", None, "stdio"), ("typed", Some("stdio"), "stdio"), ("web", Some("http"), "http")];
const ASK: &str = "選擇 [y/a/N]: ";
/// 批次 1a 之後 `http` 型已可連線；只有 `sse` 型仍回報未支援。
const NO_HTTP: &str = "HTTP MCP transport not yet supported";

fn sandbox() -> Sandbox {
    Sandbox::new().var("OMMD_TRUST_WORKSPACE", "1")
}

/// 同時有 `command` 與 `url` 的伺服器；啟動時寫出標記檔 `rec/<label>.json`。
fn both(label: &str, kind: Option<&str>, remote: &Remote) -> Value {
    let mut server = stdio(label, &[], json!({}));
    server["url"] = json!(format!("{}/{label}", remote.base()));
    match kind {
        Some(kind) => server["type"] = json!(kind),
        None => drop(server.as_object_mut().unwrap().remove("type")),
    }
    server
}

/// 三種 `type` 各一個，加上只有 `command` 的對照組 `plain`。
fn servers(remote: &Remote) -> Value {
    let mut all = json!({"plain": stdio("plain", &[], json!({}))});
    for (name, kind, _) in KINDS {
        all[name] = both(name, kind, remote);
    }
    all
}

fn command_rule(server: &Value) -> Value {
    let mut words = vec![server["command"].clone()];
    words.extend(server["args"].as_array().unwrap().clone());
    json!({ "serverCommand": words })
}

fn deny(sb: &Sandbox, rules: Vec<Value>) {
    sb.write("managed.json", &json!({ "deniedMcpServers": rules }));
}

/// 批次 1a 起 http 型伺服器會連線（會話列出工具時），因此只能要求遠端收到的請求都來自 `/web`，
/// stdio 型（`/untyped`、`/typed`）的 url 不得有任何流量。
fn assert_only_web_traffic(remote: &Remote, why: &str) {
    let targets: Vec<String> = remote.take().into_iter().map(|r| r.target).collect();
    assert!(targets.iter().all(|t| t == "/web"), "{why}：{targets:?}");
}

/// 同 [`assert_only_web_traffic`]，並要求至少有一筆 `/web`（http 型確實連線）。
fn assert_web_reached(remote: &Remote, why: &str) {
    let targets: Vec<String> = remote.take().into_iter().map(|r| r.target).collect();
    assert!(targets.iter().all(|t| t == "/web") && targets.iter().any(|t| t == "/web"), "{why}：{targets:?}");
}

/// 對三個伺服器各設一條 `serverCommand` 規則。
fn deny_commands(sb: &Sandbox, all: &Value) {
    deny(sb, KINDS.iter().map(|(name, ..)| command_rule(&all[*name])).collect());
}

fn started(sb: &Sandbox) -> Vec<&'static str> {
    ["untyped", "typed", "web", "plain"].into_iter().filter(|name| sb.started(name)).collect()
}

/// 啟動互動模式；模型 stub 要保留到測試結束。
fn interactive(sb: &Sandbox) -> (Tui, Model) {
    let model = Model::start(&[]);
    let mut cmd = sb.command(&["--permission-prompts", "auto"]);
    cmd.env("OMMD_BASE_URL", format!("http://127.0.0.1:{}", model.port)).env("OMMD_AUTH_TOKEN", "test-model-token");
    (Tui::spawn(cmd), model)
}

/// 互動：`web` 連線失敗後會重試（1＋2＋4 秒），失敗訊息在重試結束後才印，等它出現（上限 30 秒）。
fn await_web_line(tui: &Tui) {
    let start = std::time::Instant::now();
    while !tui.raw().contains("'web'") {
        assert!(start.elapsed() < std::time::Duration::from_secs(30), "等不到 'web' 的連線訊息；畫面：{:?}", tui.raw());
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

/// 等伺服器 `name` 啟動（上限 30 秒）。
fn await_started(sb: &Sandbox, name: &str) {
    let start = std::time::Instant::now();
    while !sb.started(name) {
        assert!(start.elapsed() < std::time::Duration::from_secs(30), "等不到 {name} 啟動");
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

/// 等遠端收到第一個請求（上限 30 秒），並要求請求都來自 `/web`。
fn await_web_request(remote: &Remote) {
    let start = std::time::Instant::now();
    let targets = loop {
        let targets: Vec<String> = remote.take().into_iter().map(|r| r.target).collect();
        if !targets.is_empty() {
            break targets;
        }
        assert!(start.elapsed() < std::time::Duration::from_secs(30), "http 型核准後沒有連線");
        std::thread::sleep(std::time::Duration::from_millis(20));
    };
    assert!(targets.iter().all(|t| t == "/web"), "{targets:?}");
}

/// 執行一次會話，回傳啟動過的伺服器與畫面（或 stderr）。
fn session(sb: &Sandbox, tui: bool, extra: &[&str]) -> (Vec<&'static str>, String) {
    session_waiting(sb, tui, extra, true)
}

/// `web_line`：互動模式是否等 `'web'` 出現（`web` 連線失敗時）；`web` 被規則擋下時不會出現，改等 `plain` 啟動。
fn session_waiting(sb: &Sandbox, tui: bool, extra: &[&str], web_line: bool) -> (Vec<&'static str>, String) {
    let text = if tui {
        let (tui, _model) = interactive(sb);
        tui.wait_for("❯ ");
        if web_line {
            await_web_line(&tui);
        } else {
            await_started(sb, "plain");
        }
        tui.raw()
    } else {
        let (run, seen) = sb.print(extra, &[]);
        for name in ["untyped", "typed", "web", "plain"] {
            let offered = seen.contains(&format!("mcp__{name}__echo"));
            assert_eq!(offered, sb.started(name), "模型看到的工具要與啟動的伺服器一致：{name}");
        }
        run.stderr
    };
    (started(sb), text)
}

/// `mcp list` 中伺服器 `name` 的傳輸欄。
fn listed_type<'a>(run: &'a Run, name: &str) -> &'a str {
    let row = run.stdout.lines().find(|l| l.split_whitespace().next() == Some(name));
    row.unwrap_or_else(|| panic!("沒有列出 {name}：{}", run.stdout)).split_whitespace().nth(2).unwrap()
}

#[test]
fn n1_command_rules_apply_when_a_url_is_also_set() {
    let remote = Remote::start();
    let all = servers(&remote);
    for tui in [false, true] {
        let sb = sandbox();
        deny_commands(&sb, &all);
        sb.user(all.clone());
        let (ran, text) = session(&sb, tui, &[]);
        assert_eq!(ran, ["plain"], "互動={tui}：{text}");
        // `-p` 在重試結束前就會結束，失敗訊息不一定印出；連線由 assert_web_reached 證明。
        let web_line = !tui || text.contains("'web'");
        assert!(web_line && !text.contains(NO_HTTP), "http 型沒有被規則擋下，照常以 HTTP 連線：{text}");
        assert!(!text.contains("'untyped'") && !text.contains("'typed'"), "{text}");
    }
    assert_web_reached(&remote, "http 型會話應連線到 /web");
    let sb = sandbox();
    deny_commands(&sb, &all);
    sb.write("flag.json", &json!({ "mcpServers": all }));
    let flag = sb.path("flag.json").display().to_string();
    assert_eq!(session(&sb, false, &["--mcp-config", &flag]).0, ["plain"], "--mcp-config");
    assert_only_web_traffic(&remote, "會話不得連線到 stdio 型的 url");

    sb.user(servers(&remote));
    let run = sb.list();
    assert!(!run.lists("untyped") && !run.lists("typed"), "{}", run.stdout);
    assert_eq!(listed_type(&run, "web"), "http");
    assert!(!sb.run(&["mcp", "get", "typed"]).ok, "被隱藏的伺服器視同不存在");
}

#[test]
fn n2_url_rules_hide_every_type() {
    let remote = Remote::start();
    for tui in [false, true] {
        let sb = sandbox();
        deny(&sb, vec![json!({"serverUrl": format!("{}/*", remote.base())})]);
        let mut all = servers(&remote);
        all["odd"] = both("odd", Some("ws"), &remote);
        sb.user(all);
        let (ran, text) = session_waiting(&sb, tui, &[], false);
        assert_eq!(ran, ["plain"], "互動={tui}");
        assert!(!text.contains("'web'") && !text.contains("'odd'"), "{text}");
        let run = sb.list();
        for name in ["untyped", "typed", "web", "odd"] {
            assert!(!run.lists(name), "{name}：{}", run.stdout);
        }
    }
    assert!(remote.take().is_empty());
}

#[test]
fn n3_only_the_fields_of_the_type_are_used() {
    let remote = Remote::start();
    for tui in [false, true] {
        let sb = sandbox();
        sb.user(servers(&remote));
        let (ran, text) = session(&sb, tui, &[]);
        assert_eq!(ran, ["untyped", "typed", "plain"], "互動={tui}：{text}");
        let web_line = !tui || text.contains("'web'");
        assert!(web_line && !text.contains(NO_HTTP), "{text}");
    }
    assert_web_reached(&remote, "stdio 伺服器不得連線到 url，http 型應連線到 /web");
}

#[test]
fn n4_approval_shows_what_will_run() {
    let remote = Remote::start();
    for (name, kind, actual) in KINDS {
        let sb = sandbox();
        let mut server = both(name, kind, &remote);
        server["env"] = json!({"K": "${MODA_API_KEY}"});
        server["headers"] = json!({"X": "${MY_TOKEN}"});
        sb.project(json!({ "srv": server }));
        let (mut tui, _model) = interactive(&sb);
        tui.wait_for(ASK);
        let shown = tui.raw();
        assert!(started(&sb).is_empty(), "核准前不得啟動");
        assert!(shown.contains(&format!("'srv'（{actual}）")), "{shown}");
        let (used, unused) = if actual == "stdio" {
            (["    command：python3", "    env：K="], ["    url（不會使用）：http://", "    headers（不會使用）：X"])
        } else {
            (["    url：http://", "    headers：X"], ["    command（不會使用）：python3", "    env（不會使用）：K="])
        };
        for part in used.iter().chain(&unused) {
            assert!(shown.contains(part), "{name} 缺 {part}：{shown}");
        }
        let vars = if actual == "stdio" {
            "MODA_API_KEY（金鑰）、MY_TOKEN（不會使用）"
        } else {
            "MODA_API_KEY（不會使用）、MY_TOKEN"
        };
        assert!(shown.contains(vars), "{name}：{shown}");
        assert!(remote.take().is_empty(), "{name}：核准前不得連線");
        tui.send("y\n");
        // 互動模式在背景啟動伺服器（FR-319-18），提示字元出現時不一定已啟動：先等到啟動或連線再檢查。
        if actual == "stdio" {
            await_started(&sb, name);
            assert_only_web_traffic(&remote, name);
        } else {
            await_web_request(&remote);
            assert!(!sb.started(name), "{name}：http 型不得執行 command");
        }
    }
    assert_only_web_traffic(&remote, "只有 http 型 web 可以連線");
}

#[test]
fn n5_list_get_and_health_match_what_starts() {
    let remote = Remote::start();
    let sb = sandbox();
    sb.user(servers(&remote));
    let run = sb.list();
    for (name, _, actual) in KINDS {
        assert_eq!(listed_type(&run, name), actual, "{}", run.stdout);
    }
    assert_eq!(started(&sb), ["untyped", "typed", "plain"], "健康檢查只啟動 stdio 型");
    let all = remote.take();
    assert!(all.iter().all(|r| r.target == "/web"), "健康檢查只連線到 http 型：{all:?}");
    assert_eq!(initializes(&all).len(), 1, "健康檢查只連線到 http 型");
    for (name, _, actual) in KINDS {
        let run = sb.run(&["mcp", "get", name]);
        assert!(run.stdout.contains(&format!("  傳輸：{actual}\n")), "{}", run.stdout);
        assert_eq!(run.stdout.contains("  命令：python3"), actual == "stdio", "{}", run.stdout);
        assert_eq!(run.stdout.contains("  URL：http://"), actual == "http", "{}", run.stdout);
        let all = remote.take();
        if actual == "http" {
            assert_eq!(initializes(&all).len(), 1, "{name}");
            assert!(all.iter().all(|r| r.target == "/web"), "{name}：{all:?}");
        } else {
            assert!(all.is_empty(), "{name}：非 http 型不得連線：{all:?}");
        }
    }
}

/// 不認得的 `type`：不啟動、不連線，以既有的啟動失敗訊息回報。
#[test]
fn unknown_type_neither_starts_nor_connects() {
    let remote = Remote::start();
    let sb = sandbox();
    sb.user(json!({"odd": both("odd", Some("carrier"), &remote)}));
    let (run, _) = sb.print(&[], &[]);
    assert!(run.stderr.contains("'odd'") && run.stderr.contains("unsupported type 'carrier'"), "{}", run.stderr);
    let run = sb.list();
    assert_eq!(listed_type(&run, "odd"), "carrier");
    assert!(run.stdout.contains("不支援的傳輸方式 'carrier'"), "{}", run.stdout);
    assert!(!sb.run(&["mcp", "login", "--no-browser", "odd"]).ok);
    assert!(!sb.started("odd") && remote.take().is_empty());
}

#[test]
fn login_uses_the_same_type() {
    let remote = Remote::start();
    let sb = sandbox();
    sb.user(json!({"both": both("both", None, &remote), "url": {"url": remote.base()}}));
    let run = sb.run(&["mcp", "login", "--no-browser", "both"]);
    assert!(!run.ok && run.stderr.contains("'stdio'"), "{}", run.all());
    assert!(remote.take().is_empty(), "stdio 型不得連線到 url");
    let run = sb.run(&["mcp", "login", "--no-browser", "url"]);
    assert!(run.stdout.contains("授權 URL"), "只有 url 時為遠端：{}", run.all());
}

/// 寫檔保留 `command` 與 `url` 兩者；沒有 `type` 時補上判定的類型。
#[test]
fn add_json_and_remove_keep_both_fields() {
    let remote = Remote::start();
    let sb = sandbox();
    let untouched = both("typed", None, &remote);
    sb.user(json!({"old": untouched, "gone": http(&remote.base(), json!({}))}));
    let url = remote.base();
    for (name, server, kind) in [
        ("a", json!({"command": "true", "url": url}), "stdio"),
        ("c", json!({"type": "HTTP", "command": "true", "url": url}), "http"),
    ] {
        assert!(sb.run(&["mcp", "add-json", "-s", "user", name, &server.to_string()]).ok, "{name}");
        let mut want = server;
        want["type"] = json!(kind);
        let file: Value = serde_json::from_str(&sb.read("home/.claude.json")).unwrap();
        assert_eq!(file["mcpServers"][name], want);
    }
    // D-210：只有 `url`、沒有 `type`，add-json 現在拒絕（結束碼 1、不寫入）。
    let run_b = sb.run(&[
        "mcp",
        "add-json",
        "-s",
        "user",
        "b",
        &json!({"url": url}).to_string(),
    ]);
    assert!(!run_b.ok, "只有 url 應被拒絕：{}", run_b.all());
    assert!(
        run_b.stderr.contains(r#"it has a "url" but no "type""#),
        "stderr={}",
        run_b.stderr
    );
    let file: Value = serde_json::from_str(&sb.read("home/.claude.json")).unwrap();
    assert!(file["mcpServers"].get("b").is_none(), "b 不應寫入：{file}");
    assert!(sb.run(&["mcp", "remove", "-s", "user", "gone"]).ok);
    let file: Value = serde_json::from_str(&sb.read("home/.claude.json")).unwrap();
    assert_eq!(file["mcpServers"]["old"], untouched);
    assert!(file["mcpServers"].get("gone").is_none());
}
