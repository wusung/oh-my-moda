# D-080（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** D-080（Low）：模型呼叫沒有載入的 MCP 伺服器時，錯誤訊息說明真正的原因。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-080-swe-ommd`（分支 `D-080-swe-ommd`，已建好）。

## 需求
- `.mcp.json` 的伺服器還沒核准時，說明核准方法。
- 被 `disabledMcpjsonServers` 停用時，指出該設定。
- 被 `deniedMcpServers` 禁止時，指出該政策。
- 真的沒有設定時，才提示 `--mcp-config`。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 8 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/D-080-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/mcp/unavailable.rs`
```
//! D-080：已設定但本次會話不能使用的 MCP 伺服器，以及原因。

/// 不能使用的原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unavailable {
    /// `.mcp.json` 的伺服器還沒核准。
    NotApproved,
    /// 列在 `disabledMcpjsonServers`，包含先前詢問時拒絕的紀錄。
    Disabled,
    /// 被 `deniedMcpServers` 禁止。
    Denied,
}

impl Unavailable {
    /// 模型呼叫該伺服器時的錯誤訊息。
    pub fn message(self, name: &str) -> String {
        match self {
            Self::NotApproved => format!(
                "MCP server '{name}' is configured in .mcp.json but has not been approved; approve it in an interactive ommd session, or set enabledMcpjsonServers or enableAllProjectMcpServers in ~/.ommd/settings.json"
            ),
            Self::Disabled => format!("MCP server '{name}' is configured in .mcp.json but disabled by disabledMcpjsonServers"),
            Self::Denied => format!("MCP server '{name}' is blocked by the deniedMcpServers policy"),
        }
    }
}
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/D-080-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/commands/mcp/session_load/unavailable.rs`
```
//! D-080：找出已設定但沒有載入的伺服器與原因，供模型呼叫時說明。

use super::{project_decision, ProjectDecision};
use crate::commands::mcp::config::{McpServerConfig, Scope};
use oh_my_moda_config::denied_mcp::DeniedMcpServers;
use oh_my_moda_config::mcp::{McpServer, Unavailable};
use oh_my_moda_config::mcp_expand::VarSource;
use oh_my_moda_config::mcpjson_choices::McpjsonChoices;
use std::collections::BTreeMap;

/// `configured` 為各 scope 的設定；已在 `loaded` 的略過。同名時以被政策禁止為準。
pub(super) fn find(
    configured: &[(Scope, String, McpServerConfig)],
    loaded: &BTreeMap<String, McpServer>,
    denied: &DeniedMcpServers,
    choices: &McpjsonChoices,
    vars: &dyn VarSource,
) -> BTreeMap<String, Unavailable> {
    let mut found = BTreeMap::new();
    for (scope, name, cfg) in configured.iter().filter(|(_, name, _)| !loaded.contains_key(name)) {
        if denied.hidden_reason(name, &cfg.raw().expand(vars)).is_some() {
            found.insert(name.clone(), Unavailable::Denied);
        } else if *scope == Scope::Project {
            let reason = match project_decision(name, choices) {
                ProjectDecision::Reject => Unavailable::Disabled,
                ProjectDecision::Pending => Unavailable::NotApproved,
                ProjectDecision::Load => continue,
            };
            found.entry(name.clone()).or_insert(reason);
        }
    }
    found
}
```

## 步驟 3：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/D-080-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/d080_unavailable_server.rs`
```
//! D-080：模型呼叫沒有載入的 MCP 伺服器時，說明真正的原因。
#![cfg(target_os = "linux")]

mod d196_support;

use d196_support::Case;
use serde_json::{json, Value};

const FAKE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../oh-my-moda-mcp/tests/fixtures/fake_mcp_server.py");

/// 使用者層有可用的 `ok`，專案的 `.mcp.json` 有 `proj`；模型列出 `server` 的資源。
fn call(server: &str, files: &[(&str, Value)]) -> String {
    let entry = json!({"type": "stdio", "command": "python3", "args": ["-I", FAKE]});
    let case = Case::new("bypassPermissions").call("ListMcpResourcesTool", json!({"server": server}));
    case.put("home/.claude.json", &json!({"mcpServers": {"ok": entry}}).to_string());
    case.put("work/.mcp.json", &json!({"mcpServers": {"proj": entry}}).to_string());
    for (path, content) in files {
        case.put(path, &content.to_string());
    }
    let result = case.run().result;
    assert!(!result.contains("--mcp-config") || server == "none", "{result}");
    result
}

#[test]
fn unapproved_server_explains_how_to_approve() {
    let result = call("proj", &[]);
    assert!(result.contains("has not been approved") && result.contains("enabledMcpjsonServers"), "{result}");
}

#[test]
fn disabled_server_names_the_setting() {
    let result = call("proj", &[("work/.claude/settings.json", json!({"disabledMcpjsonServers": ["proj"]}))]);
    assert!(result.contains("disabled by disabledMcpjsonServers"), "{result}");
}

#[test]
fn denied_server_names_the_policy() {
    let result = call("proj", &[("managed.json", json!({"deniedMcpServers": [{"serverName": "proj"}]}))]);
    assert!(result.contains("blocked by the deniedMcpServers policy"), "{result}");
}

/// 真的沒有設定時，才提示 `--mcp-config`。
#[test]
fn unknown_server_suggests_mcp_config() {
    let result = call("none", &[]);
    assert!(result.contains("is not configured; pass --mcp-config"), "{result}");
}
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/D-080-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/mcp.rs`（3 處，用 Edit）

1. 舊：
```
use std::path::Path;
```
新：
```
use std::path::Path;

mod unavailable;
pub use unavailable::Unavailable;
```

2. 舊：
```
Ok(Self { servers: servers.collect() })
```
新：
```
Ok(Self { servers: servers.collect(), ..Self::default() })
```

3. 舊：
```
pub struct McpConfig {
    pub servers: BTreeMap<String, McpServer>,
}
```
新：
```
pub struct McpConfig {
    pub servers: BTreeMap<String, McpServer>,
    /// 已設定但本次會話不能使用的伺服器（D-080）。
    pub unavailable: BTreeMap<String, Unavailable>,
}
```

## 步驟 5：`/home/ubuntu/Workspace/oh-my-moda-wt/D-080-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/denied_mcp.rs`（1 處，用 Edit）

1. 舊：
```
        cfg.servers.retain(|name, server| !self.hide_and_log(name, server.expanded()));
```
新：
```
        let (unavailable, servers) = (&mut cfg.unavailable, &mut cfg.servers);
        servers.retain(|name, server| {
            let hidden = self.hide_and_log(name, server.expanded());
            if hidden {
                unavailable.insert(name.clone(), crate::mcp::Unavailable::Denied); // D-080
            }
            !hidden
        });
```

## 步驟 6：`/home/ubuntu/Workspace/oh-my-moda-wt/D-080-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/commands/mcp/session_load.rs`（4 處，用 Edit）

1. 舊：
```
    scoped.servers.extend(flag.servers);
```
新：
```
    scoped.servers.extend(flag.servers);
    scoped.unavailable.extend(flag.unavailable);
```

2. 舊：
```
pub(crate) mod local_choices;
```
新：
```
pub(crate) mod local_choices;
mod unavailable;
```

3. 舊：
```
    let state = local_store::state_path();
    let project = approve_project(
```
新：
```
    let scopes = [(Scope::User, &user), (Scope::Project, &project), (Scope::Local, &local)];
    let configured: Vec<_> =
        scopes.iter().flat_map(|(scope, servers)| servers.iter().map(|(n, c)| (*scope, n.clone(), c.clone()))).collect();
    let state = local_store::state_path();
    let project = approve_project(
```

4. 舊：
```
    McpConfig { servers }
```
新：
```
    let unavailable = unavailable::find(&configured, &servers, denied, choices, &vars);
    McpConfig { servers, unavailable }
```

## 步驟 7：`/home/ubuntu/Workspace/oh-my-moda-wt/D-080-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/tool/mcp/mod.rs`（1 處，用 Edit）

1. 舊：
```
            } else {
                anyhow!("MCP server '{}' is not configured;
```
新：
```
            } else if let Some(reason) = self.config.unavailable.get(name) {
                anyhow!(reason.message(name)) // D-080
            } else {
                anyhow!("MCP server '{}' is not configured;
```

## 步驟 8：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 'BEGIN{$n=chr(10)} s{^核准機制只涵蓋 `.mcp.json`。}{v0.11.0 起（尚未出版），模型呼叫沒有載入的伺服器時，錯誤訊息會說明原因：還沒核准、被 `disabledMcpjsonServers` 停用，或被 `deniedMcpServers` 禁止。之前的版本一律顯示「沒有設定」（D-080）。$n${n}核准機制只涵蓋 `.mcp.json`。}' /home/ubuntu/Workspace/oh-my-moda-wt/D-080-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-080-swe-ommd diff --stat docs/usage.md`，應為 2 行新增。沒有輸出就是沒有改到：核對路徑是 worktree 根目錄下的 `docs/usage.md`（不是 `oh-my-moda/docs/usage.md`）後重做，修好之前不要提交。

## 步驟 9：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-080-swe-ommd status --short`（應為 5 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-080-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-080-swe-ommd commit -m 'D-080: 說明 MCP 伺服器不能使用的原因（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-080-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-080-swe-ommd show --stat HEAD`（應為 8 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/D-080-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
afc48f25dac560d56cd70300656c552b50fde911

第 4 項原始輸出：
git status --short：無輸出（已乾淨）
git show --stat HEAD：8 個檔（commit afc48f25d，131 insertions，3 deletions）
未跑測試。
