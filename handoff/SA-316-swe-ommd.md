# SA-316（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-316（Medium）第一步：MCP 伺服器白名單 `allowedMcpServers`、`allowManagedMcpServersOnly`（REQ-295）。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-316-swe-ommd`（分支 `SA-316-swe-ommd`，已建好）。

## 需求
- 設定 `allowedMcpServers` 後，只有符合的伺服器可以啟動；沒有設定時不限制，空陣列全部封鎖。先檢查黑名單，再檢查白名單。
- 遠端看 `serverUrl`，stdio 看 `serverCommand`；清單沒有該類項目時才看 `serverName`。
- managed 的 `allowManagedMcpServersOnly: true` 只採用 managed 的清單；未確切受信任的資料夾忽略專案層清單。
- 項目格式錯誤時啟動報錯，訊息含檔案路徑與索引。
- 不做：`ommd mcp add`、`add-json` 的檢查（FR-295-09）。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 6 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-316-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/denied_mcp/allowed.rs`
```
//! `allowedMcpServers`、`allowManagedMcpServersOnly`（REQ-295）。項目格式與比對沿用 `deniedMcpServers`。

use super::policy_env::PolicyEnv;
use super::url_match::url_matches;
use super::{parse_entry, DeniedMcpRule, SettingsLayer};
use crate::mcp_expand::{expand_checked, ExpandedServer};
use anyhow::{bail, Result};
use serde_json::Value;

const KEY: &str = "allowedMcpServers";
const MANAGED_ONLY: &str = "allowManagedMcpServersOnly";

/// 有效來源的白名單聯集；沒有任何來源設定時為 None（不限制）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct AllowedMcpServers {
    rules: Option<Vec<DeniedMcpRule>>,
}

fn is_project(layer: &str) -> bool {
    matches!(layer, "project" | "local")
}

/// managed 設定是否要求只採用 managed 的白名單；寫在其他層時不生效（FR-295-03）。
fn managed_only(layers: &[SettingsLayer]) -> bool {
    let mut only = false;
    for source in layers.iter().filter(|s| s.value.get(MANAGED_ONLY) == Some(&Value::Bool(true))) {
        if source.layer == "managed" {
            only = true;
        } else {
            crate::debug::log("mcp", format!("{MANAGED_ONLY} in {} settings is ignored: managed settings only", source.layer));
        }
    }
    only
}

impl AllowedMcpServers {
    /// `project_trusted`：資料夾確切受信任；否則忽略專案層的白名單（FR-295-11）。
    /// 被忽略的來源仍檢查格式（FR-295-10）。
    pub(super) fn from_layers(layers: &[SettingsLayer], project_trusted: bool) -> Result<Self> {
        let only = managed_only(layers);
        let mut rules: Option<Vec<DeniedMcpRule>> = None;
        for source in layers {
            let Some(list) = source.value.get(KEY).filter(|v| !v.is_null()) else { continue };
            let parsed = parse_list(source, list)?;
            let ignored = (only && source.layer != "managed") || (is_project(&source.layer) && !project_trusted);
            if !ignored {
                rules.get_or_insert_default().extend(parsed);
            }
        }
        if only && rules.is_none() {
            crate::debug::log("mcp", format!("{MANAGED_ONLY} is set without a managed {KEY}: MCP servers are not restricted"));
        }
        Ok(Self { rules })
    }

    /// 伺服器是否可以載入（FR-295-05）。同類型的項目存在時不看名稱，即使該項目因變數而無效。
    pub(super) fn permits(&self, name: &str, server: &ExpandedServer, env: &PolicyEnv) -> bool {
        let Some(rules) = &self.rules else { return true };
        let remote = server.transport().is_remote();
        let mut typed = rules
            .iter()
            .filter(|r| if remote { matches!(r, DeniedMcpRule::Url(_)) } else { matches!(r, DeniedMcpRule::Command(_)) })
            .peekable();
        if typed.peek().is_none() {
            return rules.iter().any(|r| matches!(r, DeniedMcpRule::Name(n) if n == name));
        }
        // 用連線時的解析結果比對，避免特殊寫法讓比對與連線看到不同主機
        let url = server.url().and_then(|u| url::Url::parse(u).ok());
        let command = server.command_line();
        typed.any(|rule| match rule {
            DeniedMcpRule::Name(_) => false,
            DeniedMcpRule::Url(pattern) => {
                let pattern = expand_checked(pattern, env, &keeps_url_scope);
                pattern.zip(url.as_ref()).is_some_and(|(p, u)| url_matches(&p, u.as_str()))
            }
            DeniedMcpRule::Command(words) => {
                words.len() == command.len()
                    && words.iter().zip(&command).all(|(w, c)| expand_checked(w, env, &|_| true).as_deref() == Some(*c))
            }
        })
    }
}

fn parse_list(source: &SettingsLayer, list: &Value) -> Result<Vec<DeniedMcpRule>> {
    let (layer, path) = (&source.layer, source.path.display());
    let Some(items) = list.as_array() else {
        bail!("{layer} settings: {KEY} in {path} must be an array, got {list}");
    };
    let mut rules = Vec::with_capacity(items.len());
    for (idx, entry) in items.iter().enumerate() {
        let rule = parse_entry(source, KEY, idx, entry)?;
        if let DeniedMcpRule::Name(name) = &rule {
            if !name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_')) {
                bail!("{layer} settings: {KEY}[{idx}] in {path}: 'serverName' may only contain letters, digits, '-' and '_', got {name:?}");
            }
        }
        rules.push(rule);
    }
    Ok(rules)
}

/// 代入值只能是主機或路徑的一部分，不能改變 URL 的 scheme、host、path 範圍（FR-295-06）。
fn keeps_url_scope(value: &str) -> bool {
    value.chars().any(|c| c.is_ascii_alphanumeric())
        && value.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

#[cfg(test)]
mod tests;
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-316-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/denied_mcp/allowed/tests.rs`
```
use super::*;
use crate::mcp_expand::{server_vars, RawServer};
use serde_json::json;

fn layer(name: &str, value: Value) -> SettingsLayer {
    SettingsLayer { layer: name.to_string(), path: format!("/cfg/{name}.json").into(), value }
}

fn server(url: Option<&str>, words: &[&str]) -> ExpandedServer {
    let args: Vec<String> = words.iter().skip(1).map(|s| s.to_string()).collect();
    let none = Default::default();
    let kind = if url.is_some() { "http" } else { "stdio" };
    RawServer { kind, command: words.first().copied(), args: &args, env: &none, url, headers: &none }.expand(&server_vars())
}

fn http(url: &str) -> ExpandedServer {
    server(Some(url), &[])
}

/// 判定一個伺服器；`trusted` 為資料夾是否確切受信任。
fn permits(layers: &[SettingsLayer], trusted: bool, name: &str, server: &ExpandedServer) -> bool {
    let mut env = PolicyEnv::default();
    layers.iter().for_each(|l| env.add_layer(&l.layer, &l.value));
    AllowedMcpServers::from_layers(layers, trusted).unwrap().permits(name, server, &env)
}

fn user(rules: Value) -> [SettingsLayer; 1] {
    [layer("user", json!({"allowedMcpServers": rules}))]
}

/// AC-295-01。
#[test]
fn unset_allows_all_and_empty_blocks_all() {
    let (stdio, remote) = (server(None, &["sh", "a.sh"]), http("https://a.test/mcp"));
    for s in [&stdio, &remote] {
        assert!(permits(&[layer("user", json!({}))], true, "x", s));
        assert!(permits(&user(Value::Null), true, "x", s));
        assert!(!permits(&user(json!([])), true, "x", s));
    }
}

/// AC-295-02、AC-295-03。
#[test]
fn typed_entries_take_over_from_names() {
    let only_command = user(json!([{"serverCommand": ["sh", "a.sh"]}]));
    assert!(permits(&only_command, true, "x", &server(None, &["sh", "a.sh"])));
    assert!(!permits(&only_command, true, "x", &server(None, &["sh", "a.sh", "b"])));
    assert!(!permits(&only_command, true, "x", &http("https://a.test/mcp")));
    let with_name = user(json!([{"serverCommand": ["sh", "a.sh"]}, {"serverName": "x"}]));
    assert!(!permits(&with_name, true, "x", &server(None, &["sh", "other.sh"])));
    assert!(permits(&with_name, true, "x", &http("https://a.test/mcp")));
    let with_url = user(json!([{"serverUrl": "https://*.a.test/*"}, {"serverName": "x"}]));
    assert!(permits(&with_url, true, "y", &http("https://api.a.test/mcp")));
    assert!(!permits(&with_url, true, "x", &http("https://b.test/mcp")));
    assert!(permits(&with_url, true, "x", &server(None, &["sh"])));
}

/// AC-295-05。
#[test]
fn layers_are_merged_unless_managed_only() {
    let (a, b) = (server(None, &["a"]), server(None, &["b"]));
    let both = |managed: Value, user: Value| {
        let layers = [layer("user", user), layer("managed", managed)];
        (permits(&layers, true, "a", &a), permits(&layers, true, "b", &b))
    };
    let (list_a, list_b) = (json!([{"serverName": "a"}]), json!([{"serverName": "b"}]));
    assert_eq!(both(json!({"allowedMcpServers": list_b}), json!({"allowedMcpServers": list_a})), (true, true));
    let only = json!({"allowedMcpServers": list_b, "allowManagedMcpServersOnly": true});
    assert_eq!(both(only, json!({"allowedMcpServers": list_a})), (false, true));
    let user_key = json!({"allowedMcpServers": list_a, "allowManagedMcpServersOnly": true});
    assert_eq!(both(json!({"allowedMcpServers": list_b}), user_key), (true, true));
    assert_eq!(both(json!({"allowManagedMcpServersOnly": true}), json!({"allowedMcpServers": list_a})), (true, true));
}

/// AC-295-07、FR-295-06。
#[test]
fn variables_come_from_managed_or_launch_env_only() {
    let rule = json!([{"serverUrl": "https://${SA316_UNSET_HOST}/*"}]);
    let remote = http("https://ok.test/mcp");
    for (name, value, allowed) in [
        ("managed", "ok.test", true),
        ("project", "ok.test", false),
        ("user", "ok.test", false),
        ("managed", "*", false),
        ("managed", "ok.test/mcp?x=", false),
        ("managed", "", false),
    ] {
        let layers = [layer(name, json!({"env": {"SA316_UNSET_HOST": value}})), layer("managed", json!({"allowedMcpServers": rule}))];
        assert_eq!(permits(&layers, true, "x", &remote), allowed, "{name}={value}");
    }
    let default = user(json!([{"serverUrl": "https://${SA316_UNSET_HOST:-ok.test}/*"}]));
    assert!(permits(&default, true, "x", &remote));
}

/// AC-295-09。
#[test]
fn bad_entries_name_the_file_and_index() {
    for entry in [json!({"serverName": "a b"}), json!("a")] {
        for name in ["user", "project"] {
            let layers = [layer(name, json!({"allowedMcpServers": [entry]}))];
            let msg = format!("{:#}", AllowedMcpServers::from_layers(&layers, false).unwrap_err());
            assert!(msg.contains("allowedMcpServers[0]") && msg.contains(&format!("/cfg/{name}.json")), "{msg}");
        }
    }
}

/// AC-295-10。
#[test]
fn untrusted_project_list_is_ignored() {
    let b = server(None, &["b"]);
    for name in ["project", "local"] {
        let project = layer(name, json!({"allowedMcpServers": [{"serverName": "b"}]}));
        let layers = [layer("user", json!({"allowedMcpServers": [{"serverName": "a"}]})), project];
        assert!(!permits(&layers, false, "b", &b), "{name}");
        assert!(permits(&layers, true, "b", &b), "{name}");
    }
}
```

## 步驟 3：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-316-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/sa316_allowed_mcp_servers.rs`
```
//! SA-316：`allowedMcpServers` 白名單（REQ-295）。使用者層有 `bad`、`ok` 兩個 stdio 伺服器。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "d179_broken_settings_mcp/harness.rs"]
mod harness;

use harness::{Sandbox, Ui};
use serde_json::json;

/// 會話啟動了哪些伺服器：（bad，ok）。
fn started(sandbox: &Sandbox, args: &[&str]) -> (bool, bool) {
    let run = sandbox.session(Ui::Print, args);
    let result = (sandbox.took("bad"), sandbox.took("ok"));
    let has = |tag: &str| run.mcp_tools.iter().any(|t| t.starts_with(&format!("mcp__{tag}__")));
    assert_eq!((has("bad"), has("ok")), result, "工具註冊須與啟動一致：{}", run.stderr);
    result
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
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-316-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/denied_mcp.rs`（12 處，用 Edit）

1. 舊：
```
mod policy_env;
```
新：
```
mod allowed;
mod policy_env;
```

2. 舊：
```
use crate::mcp_expand::ExpandedServer;
```
新：
```
use crate::mcp_expand::ExpandedServer;
use allowed::AllowedMcpServers;
```

3. 舊：
```
/// 各層 `deniedMcpServers` 的聯集。
```
新：
```
/// 各層 `deniedMcpServers` 的聯集，以及白名單 `allowedMcpServers`（REQ-295）。
```

4. 舊：
```
    rules: Vec<DenyReason>,
    env: PolicyEnv,
```
新：
```
    rules: Vec<DenyReason>,
    allowed: AllowedMcpServers,
    env: PolicyEnv,
```

5. 舊：
```
fn parse_entry(source: &SettingsLayer, idx: usize, entry: &Value) -> Result<DeniedMcpRule> {
    let at = || format!("{} settings: {}[{}] in {}", source.layer, KEY, idx, source.path.display());
```
新：
```
/// 解析 `key` 清單的一個項目；`allowedMcpServers` 共用。
fn parse_entry(source: &SettingsLayer, key: &str, idx: usize, entry: &Value) -> Result<DeniedMcpRule> {
    let at = || format!("{} settings: {}[{}] in {}", source.layer, key, idx, source.path.display());
```

6. 舊：
```
    let (key, value) = obj.iter().next().expect("len checked");
    match key.as_str() {
```
新：
```
    let (kind, value) = obj.iter().next().expect("len checked");
    match kind.as_str() {
```

7. 舊：
```
parse_entry(source, idx, entry)?
```
新：
```
parse_entry(source, KEY, idx, entry)?
```

8. 舊：
```
    /// 由各層設定檔計算聯集（純函式）。形狀錯誤時回含層級、路徑與索引的錯誤。
```
新：
```
    /// 由各層設定檔計算黑名單的聯集（純函式）；不含白名單。形狀錯誤時回含層級、路徑與索引的錯誤。
```

9. 舊：
```
Ok(Self { rules, env, broken: Vec::new() })
```
新：
```
Ok(Self { rules, env, ..Self::default() })
```

10. 舊：
```
        Ok(Self { broken: files.broken, ..Self::from_layers(&files.layers)? })
```
新：
```
        let allowed = AllowedMcpServers::from_layers(&files.layers, crate::trust::project_allow_applies())?;
        Ok(Self { broken: files.broken, allowed, ..Self::from_layers(&files.layers)? })
```

11. 舊：
```
    /// 判定是否隱藏；隱藏時在 `OMMD_DEBUG` 開啟下於 stderr 記錄原因（FR-115-07）。
```
新：
```
    /// 判定是否隱藏：先檢查黑名單，再檢查白名單（FR-295-04）。
    /// 隱藏時在 `OMMD_DEBUG` 開啟下於 stderr 記錄原因（FR-115-07）。
```

12. 舊：
```
                true
            }
            None => false,
```
新：
```
                true
            }
            None if !self.allowed.permits(name, server, &self.env) => {
                if debug_enabled() {
                    eprintln!("[mcp] server '{}' hidden by policy: not in allowedMcpServers", name);
                }
                true
            }
            None => false,
```

## 步驟 5：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-316-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/mcp_expand.rs`（1 處，用 Edit）

1. 舊：
```
fn expand_noting(s: &str, field: Field, vars: &dyn VarSource, notes: &mut Notes) -> String {
```
新：
```
/// 展開 `s`；不補其他設定檔的值。變數沒有值也沒有預設值，或值不被 `accept` 接受時為 None。
/// MCP 白名單使用（REQ-295 FR-295-06）。
pub(crate) fn expand_checked(s: &str, vars: &dyn VarSource, accept: &dyn Fn(&str) -> bool) -> Option<String> {
    let mut out = String::new();
    for segment in parse(s) {
        match segment {
            Segment::Text(text) => out.push_str(text),
            Segment::Var(var) => match vars.get(var.name) {
                Some(value) if accept(&value) => out.push_str(&value),
                Some(_) => return None,
                None => out.push_str(var.default?),
            },
        }
    }
    Some(out)
}

fn expand_noting(s: &str, field: Field, vars: &dyn VarSource, notes: &mut Notes) -> String {
```

## 步驟 6：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 'print q{**allowedMcpServers：只允許清單內的伺服器（v0.11.0 起，尚未出版，SA-316）**}, chr(10), chr(10), q{`allowedMcpServers` 的項目格式與 `deniedMcpServers` 相同，但 `serverName` 只能含英數字、`-`、`_`。沒有設定時不限制；設成空陣列時全部不啟動。先檢查 `deniedMcpServers`，再檢查白名單，兩者都通過才會啟動；`--mcp-config` 也不能繞過。}, chr(10), chr(10), q{- 遠端伺服器須符合 `serverUrl`，stdio 伺服器須符合 `serverCommand`；清單中沒有該類項目時才看 `serverName`。名稱由使用者自訂，不能當作安全控制。}, chr(10), q{- 各層的清單取聯集。managed 設定 `allowManagedMcpServersOnly: true` 時，只採用 managed 的清單。資料夾未確切受信任時，忽略專案層的清單。}, chr(10), q{- 變數只採用 managed 設定的 `env`、啟動時的環境變數與預設值；沒有值，或 `serverUrl` 的變數值含英數字、`-`、`_`、`.` 以外的字元時，該項目無效。}, chr(10), chr(10) if index($_, q{**設定檔損毀時不啟動任何 MCP 伺服器})==0' /home/ubuntu/Workspace/oh-my-moda-wt/SA-316-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-316-swe-ommd diff --stat docs/usage.md`，應為 8 行新增。沒有輸出就是沒有改到：核對路徑是 worktree 根目錄下的 `docs/usage.md`（不是 `oh-my-moda/docs/usage.md`）後重做，修好之前不要提交。

## 步驟 7：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-316-swe-ommd status --short`（應為 3 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-316-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-316-swe-ommd commit -m 'SA-316: 支援 allowedMcpServers 白名單（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-316-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-316-swe-ommd show --stat HEAD`（應為 6 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-316-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
commit c3bf4751fe379d36a14c44b740cffac071616039；第 4 項原始輸出：

--- show --stat ---
commit c3bf4751fe379d36a14c44b740cffac071616039
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 09:44:32 2026 +0800

    SA-316: 支援 allowedMcpServers 白名單（試跑）

 docs/usage.md                                      |   8 ++
 .../tests/sa316_allowed_mcp_servers.rs             |  62 +++++++++++
 .../crates/oh-my-moda-config/src/denied_mcp.rs     |  32 ++++--
 .../oh-my-moda-config/src/denied_mcp/allowed.rs    | 109 +++++++++++++++++++
 .../src/denied_mcp/allowed/tests.rs                | 117 +++++++++++++++++++++
 .../crates/oh-my-moda-config/src/mcp_expand.rs     |  17 +++
 6 files changed, 335 insertions(+), 10 deletions(-)

未跑測試。
