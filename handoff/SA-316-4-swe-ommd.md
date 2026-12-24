# SA-316-4（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-316（Medium）第四步：`ommd mcp add`、`add-json` 不能新增白名單以外的伺服器（REQ-295 FR-295-09）。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-316-4-swe-ommd`（分支 `SA-316-4-swe-ommd`，已建好）。

## 需求
- 新增不符合 `allowedMcpServers` 的伺服器時，以 exit 1 結束，不寫入設定檔（AC-295-08）。
- 沒有設定白名單，或伺服器符合白名單時，照常新增。
- 不做：Claude Desktop 匯入的檢查、忽略項目時的 debug log。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 5 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-316-4-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/sa316_mcp_add_allowlist.rs`
```
//! SA-316：`ommd mcp add`、`add-json` 不能新增白名單以外的伺服器（FR-295-09、AC-295-08）。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "d179_broken_settings_mcp/harness.rs"]
mod harness;

use harness::Sandbox;
use serde_json::json;

const ADD: [&str; 7] = ["mcp", "add", "-s", "user", "new", "sh", "a.sh"];
const ADD_JSON: [&str; 6] = ["mcp", "add-json", "-s", "user", "new", r#"{"command": "sh", "args": ["a.sh"]}"#];

/// 執行後回傳（結束碼，stderr，使用者 MCP 設定檔內容）。
fn add(sandbox: &Sandbox, args: &[&str]) -> (Option<i32>, String, String) {
    sandbox.put("home/.claude.json", "{}");
    let out = sandbox.cli(args);
    let file = std::fs::read_to_string(sandbox.path("home/.claude.json")).unwrap();
    (out.status.code(), String::from_utf8_lossy(&out.stderr).into_owned(), file)
}

#[test]
fn servers_outside_the_list_are_not_added() {
    let sandbox = Sandbox::without_servers();
    for rules in [json!([]), json!([{"serverName": "other"}]), json!([{"serverCommand": ["sh"]}, {"serverName": "new"}])] {
        sandbox.put("managed.json", json!({"allowedMcpServers": rules}));
        for args in [&ADD[..], &ADD_JSON[..]] {
            let (code, stderr, file) = add(&sandbox, args);
            assert_eq!(code, Some(1), "{rules} {args:?}: {stderr}");
            assert!(stderr.contains("'new'") && stderr.contains("allowedMcpServers"), "{stderr}");
            assert_eq!(file, "{}", "設定檔不得改變");
        }
    }
}

#[test]
fn listed_servers_are_added() {
    let sandbox = Sandbox::without_servers();
    for managed in [
        json!({}),
        json!({"allowedMcpServers": [{"serverName": "new"}]}),
        json!({"allowedMcpServers": [{"serverCommand": ["sh", "a.sh"]}]}),
    ] {
        sandbox.put("managed.json", &managed);
        for args in [&ADD[..], &ADD_JSON[..]] {
            let (code, stderr, file) = add(&sandbox, args);
            assert_eq!(code, Some(0), "{managed} {args:?}: {stderr}");
            assert!(file.contains("a.sh"), "{file}");
        }
    }
}
```

## 步驟 2：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-316-4-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/denied_mcp/allowed.rs`（1 處，用 Edit）

1. 舊：
```
impl AllowedMcpServers {
```
新：
```
/// 新增伺服器前檢查白名單；不符合時回錯誤（FR-295-09）。只讀 `allowedMcpServers`，不檢查黑名單。
pub fn check_addable(name: &str, server: &ExpandedServer) -> Result<()> {
    let layers = crate::settings::broken_files::read_policy_files().layers;
    let mut env = PolicyEnv::default();
    layers.iter().for_each(|source| env.add_layer(&source.layer, &source.value));
    let allowed = AllowedMcpServers::from_layers(&layers, crate::trust::project_allow_applies())?;
    if !allowed.permits(name, server, &env) {
        bail!("MCP server '{name}' 不在 {KEY} 允許的清單內，沒有新增");
    }
    Ok(())
}

impl AllowedMcpServers {
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-316-4-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/denied_mcp.rs`（1 處，用 Edit）

1. 舊：
```
use allowed::AllowedMcpServers;
```
新：
```
pub use allowed::check_addable;
use allowed::AllowedMcpServers;
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-316-4-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/commands/mcp/config.rs`（1 處，用 Edit）

1. 舊：
```
    add_entries(scope, cwd, &BTreeMap::from([(name.to_string(), cfg)]))
```
新：
```
    oh_my_moda_config::denied_mcp::check_addable(name, &cfg.raw().expand(&server_vars()))?;
    add_entries(scope, cwd, &BTreeMap::from([(name.to_string(), cfg)]))
```

## 步驟 5：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 'print q{- `ommd mcp add`、`add-json` 新增不符合白名單的伺服器時，以 exit 1 結束，不寫入設定檔。}, chr(10) if index($_, q{- 變數只採用 managed 設定的})==0' /home/ubuntu/Workspace/oh-my-moda-wt/SA-316-4-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-316-4-swe-ommd diff --stat docs/usage.md`，應為 1 行新增。沒有輸出就是沒有改到：核對路徑是 worktree 根目錄下的 `docs/usage.md`（不是 `oh-my-moda/docs/usage.md`）後重做，修好之前不要提交。

## 步驟 6：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-316-4-swe-ommd status --short`（應為 4 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-316-4-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-316-4-swe-ommd commit -m 'SA-316: mcp add 檢查 allowedMcpServers 白名單（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-316-4-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-316-4-swe-ommd show --stat HEAD`（應為 5 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-316-4-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
commit hash: 8997f12a186f6811399c5cbbc48ef4aa163ad67e

第 4 項原始輸出（status）：
```
(end status)
```
第 4 項原始輸出（show --stat）：
```
commit 8997f12a186f6811399c5cbbc48ef4aa163ad67e
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 10:24:04 2026 +0800

    SA-316: mcp add 檢查 allowedMcpServers 白名單（試跑）

 docs/usage.md                                      |  1 +
 .../oh-my-moda-cli/src/commands/mcp/config.rs      |  1 +
 .../tests/sa316_mcp_add_allowlist.rs               | 51 ++++++++++++++++++++++
 .../crates/oh-my-moda-config/src/denied_mcp.rs     |  1 +
 .../oh-my-moda-config/src/denied_mcp/allowed.rs    | 12 +++++
 5 files changed, 66 insertions(+)
```

未跑測試。
