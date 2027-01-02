//! SA-316：`allowedMcpServers` 白名單（REQ-295）。stdio 伺服器以啟動標記、遠端伺服器以本機 stub 收到的請求數判斷有沒有載入。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "d179_broken_settings_mcp/harness.rs"]
mod harness;

use harness::{start_stub, Bodies, Sandbox, Ui};
use serde_json::{json, Value};

/// 會話啟動了哪些伺服器：（bad，ok）。
fn started(sandbox: &Sandbox, args: &[&str]) -> (bool, bool) {
    let run = sandbox.session(Ui::Print, args, None);
    let result = (sandbox.took("bad"), sandbox.took("ok"));
    let has = |tag: &str| run.mcp_tools.iter().any(|t| t.starts_with(&format!("mcp__{tag}__")));
    assert_eq!((has("bad"), has("ok")), result, "工具註冊須與啟動一致：{}", run.stderr);
    result
}

/// 以啟動環境 `envs` 執行一次 `-p` 會話，回傳 stderr。
fn go(sandbox: &Sandbox, envs: &[(&str, &str)], args: &[&str]) -> String {
    let (port, _model) = start_stub();
    let out = sandbox.command(port).envs(envs.iter().copied()).args(args).args(["-p", "go"]).output().expect("spawn ommd");
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(out.status.success(), "{stderr}");
    stderr
}

/// 本機遠端伺服器 stub。
struct Web {
    port: u16,
    seen: Bodies,
}

impl Web {
    fn start() -> Self {
        let (port, seen) = start_stub();
        Self { port, seen }
    }

    fn server(&self, path: &str) -> Value {
        json!({"type": "http", "url": format!("http://127.0.0.1:{}{path}", self.port)})
    }

    /// `run` 期間有沒有收到請求。
    fn hit(&self, run: impl FnOnce()) -> bool {
        let count = || self.seen.lock().unwrap().len();
        let before = count();
        run();
        count() > before
    }
}

const NO_ENV: &[(&str, &str)] = &[];
const NO_ARGS: &[&str] = &[];

fn allow(rules: Value) -> Value {
    json!({"allowedMcpServers": rules})
}

fn user_servers(sandbox: &Sandbox, servers: Value) {
    sandbox.put("home/.claude.json", json!({"mcpServers": servers}));
}

#[test]
fn only_listed_servers_start() {
    let sandbox = Sandbox::new();
    for (managed, expected) in [
        (json!({}), (true, true)),
        (json!({"allowedMcpServers": []}), (false, false)),
        (json!({"allowedMcpServers": [{"serverName": "ok"}]}), (false, true)),
        (json!({"allowedMcpServers": [{"serverName": "ok"}, {"serverName": "bad"}], "deniedMcpServers": [{"serverName": "bad"}]}), (false, true)),
    ] {
        sandbox.put("managed.json", &managed);
        assert_eq!(started(&sandbox, &[]), expected, "{managed}");
    }
}

#[test]
fn mcp_config_cannot_bypass_the_list() {
    let sandbox = Sandbox::without_servers();
    sandbox.put("managed.json", json!({"allowedMcpServers": [{"serverName": "ok"}]}));
    sandbox.put("mcp.json", json!({"mcpServers": {"bad": sandbox.server("bad"), "ok": sandbox.server("ok")}}));
    let config = sandbox.path("mcp.json");
    assert_eq!(started(&sandbox, &["--mcp-config", &config, "--strict-mcp-config"]), (false, true));
}

/// AC-295-10：未信任資料夾的專案白名單不生效，信任後生效。
#[test]
fn untrusted_project_cannot_widen_the_list() {
    let sandbox = Sandbox::new();
    sandbox.put("managed.json", json!({}));
    sandbox.put("home/.ommd/settings.json", json!({"allowedMcpServers": [{"serverName": "ok"}]}));
    sandbox.put("proj/.claude/settings.json", json!({"allowedMcpServers": [{"serverName": "bad"}]}));
    assert_eq!(started(&sandbox, &[]), (false, true));
    assert_eq!(started(&sandbox, &["--trust-workspace"]), (true, true));
}

#[test]
fn malformed_list_is_an_error() {
    let sandbox = Sandbox::new();
    sandbox.put("managed.json", json!({"allowedMcpServers": ["ok"]}));
    let out = sandbox.cli(&["-p", "go"]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{stderr}");
    assert!(stderr.contains("allowedMcpServers[0]") && stderr.contains("managed.json"), "{stderr}");
    assert!(!sandbox.took("ok"));
}

/// AC-295-01、02：命令型項目只放行完全相同的命令；沒有網址型項目時，遠端伺服器要靠名稱。
#[test]
fn command_entries_match_the_whole_command() {
    let sandbox = Sandbox::without_servers();
    let web = Web::start();
    let mut extra = sandbox.server("bad");
    extra["args"].as_array_mut().unwrap().push(json!("extra"));
    let same = sandbox.server("ok");
    let command = json!([same["command"], same["args"][0], same["args"][1]]);
    user_servers(&sandbox, json!({"bad": extra, "ok": same, "web": web.server("/mcp")}));
    for (managed, expected) in [
        (json!({}), (true, true, true)),
        (allow(json!([])), (false, false, false)),
        (allow(json!([{"serverCommand": command}])), (false, true, false)),
    ] {
        sandbox.put("managed.json", &managed);
        let hit = web.hit(|| {
            go(&sandbox, &[], &[]);
        });
        assert_eq!((sandbox.took("bad"), sandbox.took("ok"), hit), expected, "{managed}");
    }
}

/// AC-295-03：有命令型項目時，stdio 伺服器不看名稱；遠端伺服器沒有網址型項目，仍看名稱。
#[test]
fn a_name_does_not_replace_a_command_entry() {
    let sandbox = Sandbox::without_servers();
    let web = Web::start();
    let list = allow(json!([{"serverCommand": ["other"]}, {"serverName": "ok"}]));
    user_servers(&sandbox, json!({"ok": sandbox.server("ok")}));
    for (managed, expected) in [(&list, false), (&allow(json!([{"serverName": "ok"}])), true)] {
        sandbox.put("managed.json", managed);
        go(&sandbox, &[], &[]);
        assert_eq!(sandbox.took("ok"), expected, "{managed}");
    }
    user_servers(&sandbox, json!({"ok": web.server("/mcp")}));
    for (managed, expected) in [(&list, true), (&allow(json!([{"serverCommand": ["other"]}])), false)] {
        sandbox.put("managed.json", managed);
        let hit = web.hit(|| {
            go(&sandbox, &[], &[]);
        });
        assert_eq!(hit, expected, "{managed}");
    }
}

/// AC-295-05：各層取聯集；`allowManagedMcpServersOnly` 只在 managed 設定生效。
#[test]
fn layers_are_merged_unless_managed_only() {
    let sandbox = Sandbox::new();
    let user = |only: bool| {
        let mut value = allow(json!([{"serverName": "bad"}]));
        if only {
            value["allowManagedMcpServersOnly"] = json!(true);
        }
        value
    };
    let mut managed_only = allow(json!([{"serverName": "ok"}]));
    managed_only["allowManagedMcpServersOnly"] = json!(true);
    let ok = allow(json!([{"serverName": "ok"}]));
    for (managed, user, expected) in [(&ok, user(false), (true, true)), (&managed_only, user(false), (false, true)), (&ok, user(true), (true, true))] {
        sandbox.put("managed.json", managed);
        sandbox.put("home/.ommd/settings.json", &user);
        assert_eq!(started(&sandbox, &[]), expected, "managed={managed} user={user}");
    }
    // managed 只有開關、沒有白名單：不限制，並在 debug log 說明。
    const NOTE: &str = "MCP servers are not restricted";
    for (managed, noted) in [(json!({"allowManagedMcpServersOnly": true}), true), (managed_only.clone(), false)] {
        sandbox.put("managed.json", &managed);
        sandbox.put("home/.ommd/settings.json", user(false));
        let stderr = go(&sandbox, &[], &["--debug=mcp"]);
        assert_eq!((sandbox.took("bad"), sandbox.took("ok")), (noted, true), "{managed}");
        assert_eq!(stderr.contains(NOTE), noted, "{managed}: {stderr}");
    }
}

/// AC-295-13：白名單不忽略結尾的 `/` 與查詢字串；同一條規則放在黑名單時會忽略。
#[test]
fn url_entries_keep_the_trailing_slash_and_query() {
    let sandbox = Sandbox::without_servers();
    let web = Web::start();
    let exact = format!("http://127.0.0.1:{}/mcp", web.port);
    let any = format!("http://127.0.0.1:{}/*", web.port);
    for (managed, expected) in [
        (allow(json!([{"serverUrl": exact}])), [true, false, false]),
        (allow(json!([{"serverUrl": any}])), [true, true, true]),
        (json!({"deniedMcpServers": [{"serverUrl": exact}]}), [false, false, false]),
    ] {
        sandbox.put("managed.json", &managed);
        for (path, expected) in ["/mcp", "/mcp/", "/mcp?x=1"].into_iter().zip(expected) {
            user_servers(&sandbox, json!({"web": web.server(path)}));
            let hit = web.hit(|| {
                go(&sandbox, &[], &[]);
            });
            assert_eq!(hit, expected, "{managed} {path}");
        }
    }
}

/// AC-295-07：專案設定的 `env` 不能讓項目生效，信任資料夾後也一樣；啟動環境的值可以。
#[test]
fn project_env_does_not_reach_the_list() {
    let sandbox = Sandbox::without_servers();
    let web = Web::start();
    sandbox.put("managed.json", allow(json!([{"serverUrl": format!("http://${{V}}:{}/*", web.port)}])));
    user_servers(&sandbox, json!({"web": web.server("/mcp")}));
    let project = json!({"env": {"V": "127.0.0.1"}});
    for (settings, envs, args, expected) in [
        (&project, NO_ENV, NO_ARGS, false),
        (&project, NO_ENV, &["--trust-workspace"][..], false),
        (&json!({}), &[("V", "127.0.0.1")][..], NO_ARGS, true),
    ] {
        sandbox.put("proj/.claude/settings.json", settings);
        let hit = web.hit(|| {
            go(&sandbox, envs, args);
        });
        assert_eq!(hit, expected, "{settings} {envs:?} {args:?}");
    }
}

/// `ommd mcp list` 的健康檢查不連線、不啟動被封鎖的伺服器。
#[test]
fn mcp_list_does_not_contact_blocked_servers() {
    let sandbox = Sandbox::without_servers();
    let web = Web::start();
    user_servers(&sandbox, json!({"bad": sandbox.server("bad"), "web": web.server("/mcp")}));
    for (name, expected) in [("other", false), ("web", true)] {
        sandbox.put("managed.json", allow(json!([{"serverName": name}])));
        let hit = web.hit(|| {
            let out = sandbox.cli(&["mcp", "list"]);
            assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        });
        assert_eq!((hit, sandbox.took("bad")), (expected, false), "{name}");
    }
}

/// FR-295-06：debug log 記錄無效項目的位置與變數名稱，不含變數值。
#[test]
fn debug_log_names_the_variable_but_not_its_value() {
    let sandbox = Sandbox::new();
    sandbox.put("managed.json", allow(json!([{"serverName": "ok"}, {"serverUrl": "https://${V}/*"}])));
    const IGNORED: &str = "allowedMcpServers[1] matches no server";
    for (envs, reason) in [
        (&[("V", "secret.test/x")][..], Some("the value of variable V does not fit")),
        (NO_ENV, Some("variable V is not set")),
        (&[("V", "secret.test")][..], None),
    ] {
        let stderr = go(&sandbox, envs, &["--debug=mcp"]);
        assert_eq!(stderr.contains(IGNORED), reason.is_some(), "{envs:?}: {stderr}");
        assert!(reason.is_none_or(|reason| stderr.contains(reason)), "{envs:?}: {stderr}");
        assert!(!stderr.contains("secret"), "{envs:?}: {stderr}");
    }
}
