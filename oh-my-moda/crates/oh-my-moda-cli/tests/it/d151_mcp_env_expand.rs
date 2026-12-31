//! D-151（REQ-299）：MCP 設定的 `${VAR}`、`${VAR:-default}` 展開、變數來源與寫入。
#![cfg(unix)]

use crate::d151_support::{http, initializes, stdio, Remote, Sandbox};
use serde_json::{json, Map, Value};
use crate::d151_support;

/// REQ-299 C1～C9、C11：(寫法, 結果)。
const SYNTAX: &[(&str, &str)] = &[
    ("${V1}", "one"),
    ("x${V1}y", "xoney"),
    ("${UNSET}", "${UNSET}"),
    ("${UNSET:-dflt}", "dflt"),
    ("${UNSET:-}", ""),
    ("${UNSET:-a:-b}", "a:-b"),
    ("${EMPTY}", ""),
    ("${EMPTY:-dflt}", ""),
    ("$V1", "$V1"),
    ("${V1", "${V1"),
    ("${}", "${}"),
    ("${ V1 }", "${ V1 }"),
    ("${1X:-d}", "${1X:-d}"),
    ("${V-1:-d}", "${V-1:-d}"),
    ("${V1-d}", "${V1-d}"),
    ("${UNSET:=d}", "${UNSET:=d}"),
    ("${V1:+z}", "${V1:+z}"),
    ("${UNSET:-${V1}}", "${V1}"),
    ("${NEST}", "${V1}"),
    ("$${V1}", "$one"),
    ("\\${V1}", "\\one"),
    ("${SPACES}", "a b  c"),
];

#[test]
fn ac299_01_syntax_in_args_and_env() {
    let sb = Sandbox::new().var("V1", "one").var("EMPTY", "").var("NEST", "${V1}").var("SPACES", "a b  c");
    let args: Vec<&str> = SYNTAX.iter().map(|(s, _)| *s).collect();
    let env: Map<String, Value> = SYNTAX.iter().enumerate().map(|(i, (s, _))| (format!("K{i}"), json!(s))).collect();
    sb.user(json!({"t": stdio("t", &args, Value::Object(env))}));
    sb.list();
    let (argv, env) = sb.take("t");
    assert_eq!(argv.len(), SYNTAX.len(), "參數個數不得改變：{argv:?}");
    for (i, (written, expected)) in SYNTAX.iter().enumerate() {
        assert_eq!(argv[i], *expected, "args：{written}");
        assert_eq!(env[&format!("K{i}")], *expected, "env：{written}");
    }
}

#[test]
fn ac299_02_every_field_expands_but_names_do_not() {
    let remote = Remote::start();
    let sb = Sandbox::new().var("V1", "one").var("PY", "python3").var("HOSTP", &format!("127.0.0.1:{}", remote.port));
    let with_command = |label: &str, command: &str, env: Value| {
        let mut server = stdio(label, &[], env);
        server["command"] = json!(command);
        server
    };
    sb.user(json!({
        "a": with_command("a", "${PY}", json!({"${V1}": "name"})),
        "b": with_command("b", "${NOCMD:-python3}", json!({})),
        "web": http("http://${HOSTP}/${V1}", json!({"X-V": "<${V1}>"})),
        // `{`、`}` 不是合法的標頭名稱字元：名稱不展開，因此不會送出請求。
        "name": http("http://${HOSTP}/name", json!({"X-${V1}": "v"})),
    }));
    let run = sb.list();
    let (_, env) = sb.take("a");
    assert_eq!(env["${V1}"], "name", "env 鍵名不展開");
    assert!(!env.contains_key("one"));
    assert!(sb.started("b"));
    let all = remote.take();
    assert_eq!(initializes(&all).len(), 1, "標頭名稱不得展開後送出：{all:?}");
    // 每一個請求（含 notifications/initialized）都要符合：路徑正確、標頭值已展開、沒有展開後的標頭名稱。
    for req in &all {
        assert_eq!(req.target, "/one", "{:?}", req);
        assert_eq!(req.header("x-v"), Some("<one>"), "{:?}", req);
        assert!(req.headers.iter().all(|(k, _)| k != "x-one"), "標頭名稱不得展開後送出：{:?}", req);
    }
    assert_eq!(run.stdout.matches("健康檢查：可達").count(), 3, "{}", run.stdout);
}

/// 四種來源在 `ommd -p` 會話都收到展開後的值；前三種與健康檢查收到的相同。
#[test]
fn ac299_03_all_sources_match_between_session_and_health_check() {
    let sb = Sandbox::new().var("V1", "one").var("MODA_API_KEY", "FAKE-KEY-VALUE");
    let server = |label: &str| stdio(label, &["${V1}", "${UNSET}", "${UNSET:-d}"], json!({"K": "<${V1}>", "S": "${MODA_API_KEY}"}));
    sb.user(json!({"user": server("user")}));
    sb.local(json!({"local": server("local")}));
    sb.project(json!({"project": server("project")}));
    sb.write("home/.ommd/settings.json", &json!({"enabledMcpjsonServers": ["project"]}));
    sb.write("flag.json", &json!({"mcpServers": {"flag": server("flag")}}));
    let expected = ["one", "${UNSET}", "d"];

    sb.list();
    for label in ["user", "local", "project"] {
        let (argv, env) = sb.take(label);
        assert_eq!(argv, expected, "健康檢查／{label}");
        assert_eq!((&env["K"], &env["S"]), (&json!("<one>"), &json!("FAKE-KEY-VALUE")), "健康檢查／{label}");
    }
    let flag = sb.path("flag.json").display().to_string();
    let (_, seen) = sb.print(&["--mcp-config", &flag], &["mcp__flag__echo", "mcp__user__echo"]);
    assert_eq!(seen.matches("\"tool_result\"").count(), 3, "兩次工具呼叫都要有結果：{seen}");
    assert!(!seen.contains("\"is_error\":true"), "{seen}");
    for label in ["user", "local", "project", "flag"] {
        let (argv, env) = sb.take(label);
        assert_eq!(argv, expected, "會話／{label}");
        assert_eq!((&env["K"], &env["S"]), (&json!("<one>"), &json!("FAKE-KEY-VALUE")), "會話／{label}");
    }
}

/// 專案層與 local 層的 `env` 不影響展開，資料夾信任與否都一樣。
#[test]
fn ac299_04_project_and_local_settings_env_do_not_take_part() {
    for trusted in [false, true] {
        let mut sb = Sandbox::new().var("T", "shell");
        if trusted {
            sb.set("OMMD_TRUST_WORKSPACE", "1");
        }
        for file in ["proj/.claude/settings.json", "proj/.claude/settings.local.json"] {
            sb.write(file, &json!({"env": {"T": "pset", "ONLY_PROJECT": "pset"}}));
        }
        sb.write("home/.ommd/settings.json", &json!({"enabledMcpjsonServers": ["project"]}));
        let server = |label: &str| stdio(label, &["${T}", "${ONLY_PROJECT}"], json!({}));
        sb.user(json!({"user": server("user")}));
        sb.local(json!({"local": server("local")}));
        sb.project(json!({"project": server("project")}));
        for session in [false, true] {
            if session {
                sb.print(&[], &[]);
            } else {
                sb.list();
            }
            for label in ["user", "local", "project"] {
                assert_eq!(sb.take(label).0, ["shell", "${ONLY_PROJECT}"], "{label}，信任={trusted}，會話={session}");
            }
        }
    }
}

#[test]
fn ac299_05_server_env_does_not_take_part() {
    let sb = Sandbox::new();
    sb.user(json!({"t": stdio("t", &["${OWN}"], json!({"OWN": "x", "REF": "${OWN}"}))}));
    sb.list();
    let (argv, env) = sb.take("t");
    assert_eq!(argv, ["${OWN}"]);
    assert_eq!((&env["OWN"], &env["REF"]), (&json!("x"), &json!("${OWN}")));
}

/// `add`、`add-json`、`remove` 逐字保留原文，其他條目不被改寫。
#[test]
fn ac299_14_writes_keep_the_original_text() {
    let sb = Sandbox::new().var("T", "expanded-value-of-t");
    let ok = |args: &[&str]| {
        let run = sb.run(args);
        assert!(run.ok, "{args:?}：{}", run.all());
        assert!(!run.all().contains("expanded-value-of-t"), "{args:?} 印出展開後的值：{}", run.all());
    };
    ok(&["mcp", "add", "-s", "user", "--env", "K=${T}", "cmd", "--", "python3", "${T}", "${T:-d}"]);
    ok(&["mcp", "add", "-s", "user", "--transport", "http", "--header", "X-1: ${T:-d}", "web", "http://127.0.0.1:9/${T}"]);
    ok(&["mcp", "add-json", "-s", "user", "json", r#"{"type":"http","url":"http://127.0.0.1:9/${T:-d}"}"#]);
    ok(&["mcp", "add", "-s", "user", "gone", "--", "true"]);
    let expected = json!({
        "cmd": {"type": "stdio", "command": "python3", "args": ["${T}", "${T:-d}"], "env": {"K": "${T}"}},
        "web": {"type": "http", "url": "http://127.0.0.1:9/${T}", "headers": {"X-1": "${T:-d}"}},
        "json": {"type": "http", "url": "http://127.0.0.1:9/${T:-d}"},
    });
    ok(&["mcp", "remove", "-s", "user", "gone"]);
    let saved: Value = serde_json::from_str(&sb.read("home/.claude.json")).unwrap();
    assert_eq!(saved["mcpServers"], expected);
}
