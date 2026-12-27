//! D-145 範圍 10：設定檔 `env` 的代理變數生效。
//!
//! 端點與代理都是本機 stub；代理收到請求而端點沒有直接收到，才算經過代理。
#![cfg(target_os = "linux")]

use crate::network_support::{Output, Sandbox, Stub, REPLY};
use serde_json::{json, Value};
use crate::network_support;

/// 階段 A 生效的層與設定檔。
const LAYERS: [(&str, &str); 4] = [
    ("managed", "managed.json"),
    ("custom", "custom.json"),
    ("~/.ommd", "home/.ommd/settings.json"),
    ("~/.claude", "home/.claude/settings.json"),
];

struct Net {
    endpoint: Stub,
    /// shell 指定的代理。
    shell: Stub,
    /// 設定檔指定的代理。
    file: Stub,
}

impl Net {
    fn new() -> Self {
        Self { endpoint: Stub::start(), shell: Stub::start(), file: Stub::start() }
    }

    fn sandbox(&self) -> Sandbox {
        Sandbox::new(&self.endpoint.url())
    }

    /// 只有 `used` 收到請求。
    #[track_caller]
    fn assert_only(&self, used: &Stub, case: &str) {
        for (name, stub) in [("端點", &self.endpoint), ("shell 的代理", &self.shell), ("設定檔的代理", &self.file)] {
            let hit = !stub.seen().is_empty();
            assert_eq!(hit, stub.port == used.port, "{case}：{name} 收到 {:?}", stub.seen());
        }
    }
}

fn authenticated(stub: &Stub) -> String {
    format!("http://fakeuser:fakepass@127.0.0.1:{}", stub.port)
}

/// 寫入 `file` 的 `env` 並執行 `-p`。
#[track_caller]
fn run(sb: &Sandbox, file: &str, env: Value) -> Output {
    let path = sb.write(file, json!({ "env": env }));
    let path = path.display().to_string();
    if file == "custom.json" { sb.run(&["--settings", &path, "-p", "go"]) } else { sb.run(&["-p", "go"]) }
}

#[track_caller]
fn assert_replied(out: &Output, case: &str) {
    assert_eq!(out.code, Some(0), "{case}：{}", out.stderr);
    assert!(out.stdout.contains(REPLY), "{case}：{}", out.stdout);
}

/// 只有設定檔、兩者都有時，都走設定檔的代理。
#[test]
fn every_layer_sets_the_proxy() {
    for (layer, file) in LAYERS {
        for name in ["HTTP_PROXY", "http_proxy", "ALL_PROXY", "all_proxy"] {
            for shell in [false, true] {
                let net = Net::new();
                let mut sb = net.sandbox();
                if shell {
                    sb = sb.with(name, &authenticated(&net.shell));
                }
                let case = format!("{layer} {name} shell={shell}");
                assert_replied(&run(&sb, file, json!({name: authenticated(&net.file)})), &case);
                net.assert_only(&net.file, &case);
            }
        }
    }
}

/// https 端點經由 `CONNECT`；stub 拒絕連線，所以請求失敗，也不改為直接連線。
#[test]
fn https_proxy_applies_to_https_endpoints() {
    for name in ["HTTPS_PROXY", "https_proxy"] {
        let net = Net::new();
        let sb = net.sandbox().with("OMMD_BASE_URL", "https://moda.example.invalid").with(name, &authenticated(&net.shell));
        let out = run(&sb, "home/.ommd/settings.json", json!({name: authenticated(&net.file)}));
        assert_ne!(out.code, Some(0), "{name}");
        net.assert_only(&net.file, name);
        assert!(net.file.seen().iter().all(|r| r.starts_with("CONNECT moda.example.invalid:443")), "{:?}", net.file.seen());
    }
}

/// 大小寫是不同的名稱，都有值時用小寫（與 Claude Code 2.1.358 相同），不論來源。
#[test]
fn lowercase_wins_when_both_are_set() {
    for (upper, lower) in [("HTTP_PROXY", "http_proxy"), ("ALL_PROXY", "all_proxy")] {
        let net = Net::new();
        let sb = net.sandbox().with(lower, &authenticated(&net.shell));
        assert_replied(&run(&sb, "home/.ommd/settings.json", json!({upper: authenticated(&net.file)})), upper);
        net.assert_only(&net.shell, &format!("shell {lower}、設定檔 {upper}"));

        let net = Net::new();
        let sb = net.sandbox().with(upper, &authenticated(&net.shell));
        assert_replied(&run(&sb, "home/.ommd/settings.json", json!({lower: authenticated(&net.file)})), lower);
        net.assert_only(&net.file, &format!("shell {upper}、設定檔 {lower}"));
    }
}

#[test]
fn no_proxy_applies() {
    for (layer, file) in LAYERS {
        for name in ["NO_PROXY", "no_proxy"] {
            let net = Net::new();
            let sb = net.sandbox().with("HTTP_PROXY", &authenticated(&net.shell)).with(name, "x.test");
            let env = json!({"HTTP_PROXY": authenticated(&net.file), name: "127.0.0.1"});
            assert_replied(&run(&sb, file, env), name);
            net.assert_only(&net.endpoint, &format!("{layer} {name}"));
        }
    }
}

/// `no_proxy` 與 `NO_PROXY` 都有值時用小寫。
#[test]
fn lowercase_no_proxy_wins() {
    for (shell, file, direct) in [
        (("no_proxy", "127.0.0.1"), ("NO_PROXY", "x.test"), true),
        (("no_proxy", "x.test"), ("NO_PROXY", "127.0.0.1"), false),
        (("NO_PROXY", "x.test"), ("no_proxy", "127.0.0.1"), true),
        (("NO_PROXY", "127.0.0.1"), ("no_proxy", "x.test"), false),
    ] {
        let net = Net::new();
        let sb = net.sandbox().with(shell.0, shell.1);
        let env = json!({"HTTP_PROXY": authenticated(&net.file), file.0: file.1});
        let case = format!("shell {shell:?}、設定檔 {file:?}");
        assert_replied(&run(&sb, "home/.ommd/settings.json", env), &case);
        net.assert_only(if direct { &net.endpoint } else { &net.file }, &case);
    }
}

/// 設定檔的空字串取消 shell 的代理。
#[test]
fn an_empty_value_turns_the_proxy_off() {
    let net = Net::new();
    let sb = net.sandbox().with("HTTP_PROXY", &authenticated(&net.shell));
    assert_replied(&run(&sb, "home/.ommd/settings.json", json!({"HTTP_PROXY": ""})), "空字串");
    net.assert_only(&net.endpoint, "空字串");
}

/// 專案層與 local 層的代理收到 0 個請求。
#[test]
fn project_proxies_are_not_used() {
    for file in ["proj/.claude/settings.json", "proj/.claude/settings.local.json"] {
        let net = Net::new();
        let mut env = serde_json::Map::new();
        for name in ["HTTP_PROXY", "http_proxy", "HTTPS_PROXY", "https_proxy", "ALL_PROXY", "all_proxy"] {
            env.insert(name.into(), json!(authenticated(&net.file)));
        }
        assert_replied(&run(&net.sandbox(), file, Value::Object(env)), file);
        net.assert_only(&net.endpoint, file);
    }
}

/// 設定檔的無效代理在啟動時報錯，並寫出檔案。
#[test]
fn an_invalid_settings_proxy_names_the_file() {
    for (layer, file) in LAYERS {
        for name in ["HTTP_PROXY", "https_proxy"] {
            let net = Net::new();
            let sb = net.sandbox().with(name, &authenticated(&net.shell));
            let out = run(&sb, file, json!({name: format!("{}x", authenticated(&net.file))}));
            let path = sb.path(file).display().to_string();
            assert_eq!(out.code, Some(1), "{layer} {name}：{}", out.stderr);
            assert!(out.stderr.contains(name) && out.stderr.contains(&path), "{layer} {name}：{}", out.stderr);
            for stub in [&net.endpoint, &net.shell, &net.file] {
                assert!(stub.seen().is_empty(), "{layer} {name}");
            }
        }
    }
}

/// shell 的無效代理被設定檔的有效值蓋過時不報錯；低層的無效值被高層蓋過時也一樣。
#[test]
fn a_valid_settings_proxy_replaces_an_invalid_one() {
    for (layer, file) in LAYERS {
        let net = Net::new();
        let sb = net.sandbox().with("HTTP_PROXY", &format!("{}x", authenticated(&net.shell)));
        assert_replied(&run(&sb, file, json!({"HTTP_PROXY": authenticated(&net.file)})), layer);
        net.assert_only(&net.file, layer);
    }
    let net = Net::new();
    let sb = net.sandbox();
    sb.write("home/.ommd/settings.json", json!({"env": {"HTTP_PROXY": format!("{}x", authenticated(&net.shell))}}));
    assert_replied(&run(&sb, "managed.json", json!({"HTTP_PROXY": authenticated(&net.file)})), "managed 蓋過使用者層");
    net.assert_only(&net.file, "managed 蓋過使用者層");
}

/// 對照：shell 的無效代理仍報錯，訊息不寫設定檔。
#[test]
fn an_invalid_shell_proxy_still_stops() {
    let net = Net::new();
    let sb = net.sandbox().with("HTTP_PROXY", &format!("{}x", authenticated(&net.shell)));
    let out = run(&sb, "home/.ommd/settings.json", json!({"T_X": "1"}));
    assert_eq!(out.code, Some(1), "{}", out.stderr);
    assert!(out.stderr.contains("HTTP_PROXY") && !out.stderr.contains("settings.json"), "{}", out.stderr);
}
