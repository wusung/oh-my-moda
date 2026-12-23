# SA-334（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-334（Medium）的一部分：safe mode 不啟動 MCP 伺服器（REQ-051 FR-051-02、AC-051-02）。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-334-swe-ommd`（分支 `SA-334-swe-ommd`，已建好）。

## 需求
- `--safe-mode` 時，使用者層、`.mcp.json`、`--mcp-config` 的 MCP 伺服器都不啟動，也不讀取 `--mcp-config`；設定檔損毀的警告（D-179）照舊。
- 啟動提示、`--help` 與 usage 同步更新；D-174、D-179 兩個測試的預期一併調整。
- 不做：`AGENTS.md`、`--agents`、`CLAUDE_CODE_SAFE_MODE`、背景工作階段重啟。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 7 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-334-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/sa334_safe_mode_mcp.rs`
```
//! SA-334（REQ-051 FR-051-02、AC-051-02）：safe mode 不啟動任何 MCP 伺服器，也不讀取其設定。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "d179_broken_settings_mcp/harness.rs"]
mod harness;

use harness::{Sandbox, Ui};
use serde_json::json;

const TAGS: [&str; 3] = ["user", "project", "flag"];

/// 使用者層、已核准的 `.mcp.json`、`--mcp-config` 各一個伺服器。
fn sandbox() -> Sandbox {
    let s = Sandbox::without_servers();
    for (file, tag) in [("home/.claude.json", "user"), ("proj/.mcp.json", "project"), ("flag.json", "flag")] {
        s.put(file, json!({"mcpServers": {tag: s.server(tag)}}));
    }
    s.put("home/.ommd/settings.json", json!({"enabledMcpjsonServers": ["project"]}));
    s
}

#[test]
fn no_server_starts_in_safe_mode() {
    let s = sandbox();
    let flag = s.path("flag.json");
    for ui in [Ui::Print, Ui::Tui] {
        let normal = s.session(ui, &["--mcp-config", &flag]);
        assert_eq!(TAGS.map(|t| s.took(t)), [true; 3], "對照 {ui:?}：一般模式應全部啟動 {}", normal.stderr);
        for tag in TAGS {
            let prefix = format!("mcp__{tag}__");
            assert!(normal.mcp_tools.iter().any(|t| t.starts_with(&prefix)), "對照 {ui:?} {tag}：{:?}", normal.mcp_tools);
        }

        let safe = s.session(ui, &["--safe-mode", "--mcp-config", &flag]);
        assert_eq!(TAGS.map(|t| s.took(t)), [false; 3], "{ui:?}：safe mode 不得啟動 {}", safe.stderr);
        assert!(safe.mcp_tools.is_empty(), "{ui:?}：{:?}", safe.mcp_tools);
    }
}

/// 停用的項目不讀取：內容錯誤的 `--mcp-config` 不會讓 safe mode 結束。
#[test]
fn invalid_mcp_config_is_not_read_in_safe_mode() {
    let s = Sandbox::without_servers();
    s.put("bad.json", "{bad");
    let bad = s.path("bad.json");
    let normal = s.cli(&["--mcp-config", &bad, "-p", "go"]);
    assert_eq!(normal.status.code(), Some(1), "對照：一般模式應結束");
    // `session` 會檢查結束碼為 0。
    let safe = s.session(Ui::Print, &["--safe-mode", "--mcp-config", &bad]);
    assert!(safe.stdout.contains("done"), "{}", safe.stderr);
    assert!(!safe.stderr.contains("--mcp-config"), "{}", safe.stderr);
}
```

## 步驟 2：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-334-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/setup.rs`（2 處，用 Edit）

1. 舊：
```
/// and no `.mcp.json` approval is asked or recorded.
```
新：
```
/// and no `.mcp.json` approval is asked or recorded.
/// SA-334: safe mode loads no MCP server and does not read --mcp-config; the D-179
/// warning about broken settings files is still printed.
```

2. 舊：
```
blocks_session(args, &denied);
```
新：
```
blocks_session(args, &denied);
    if args.safe_mode {
        return McpConfig::empty();
    }
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-334-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/setup/safe_mode_notice.rs`（3 處，用 Edit）

1. 舊：
```
；MCP、AGENTS.md、`--agents` 的停用屬 SA-334）
```
新：
```
；MCP 伺服器在 `resolve_mcp_config` 停用；AGENTS.md、`--agents` 尚未停用，屬 SA-334）
```

2. 舊：
```
(hooks, plugins, skills, keybindings
```
新：
```
(hooks, plugins, skills, MCP servers, keybindings
```

3. 舊：
```
AGENTS.md, MCP servers, --agents.
```
新：
```
AGENTS.md, --agents.
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-334-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/args.rs`（1 處，用 Edit）

1. 舊：
```
停用自訂項目（hooks、plugins、skills、keybindings
```
新：
```
停用自訂項目（hooks、plugins、skills、MCP 伺服器、keybindings
```

## 步驟 5：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-334-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/d174_safe_mode_policy.rs`（2 處，用 Edit）

1. 舊：
```
                // safe mode 停用 MCP 伺服器屬 SA-334；此處只驗證限制在兩種模式都有效。
                assert_eq!(s.exists("server-ran"), !denied,
```
新：
```
                // safe mode 一律不啟動 MCP 伺服器（SA-334）。
                assert_eq!(s.exists("server-ran"), !denied && !safe,
```

2. 舊：
```
"hooks", "plugins", "Still in effect:"
```
新：
```
"hooks", "plugins", "MCP servers", "Still in effect:"
```

## 步驟 6：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-334-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/d179_broken_settings_mcp.rs`（2 處，用 Edit）

1. 舊：
```
/// 同時驗證 AC-115-17：修好後恢復。
```
新：
```
/// 同時驗證 AC-115-17：修好後恢復；safe mode 修好後不再警告，但仍不啟動（SA-334）。
```

2. 舊：
```
        assert_started(&s, &s.session(ui, args), false, &format!("修復後 {case}"));
```
新：
```
        let fixed = s.session(ui, args);
        if args.is_empty() {
            assert_started(&s, &fixed, false, &format!("修復後 {case}"));
        } else {
            assert_eq!([s.took("bad"), s.took("ok")], [false, false], "修復後 {case} {}", fixed.stderr);
            assert!(!fixed.stderr.contains(NOT_STARTED), "修復後 {case} {}", fixed.stderr);
        }
```

## 步驟 7：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 's{狀態列；外掛；技能；設定檔中的}{狀態列；外掛；技能；所有 MCP 伺服器（含 `.mcp.json` 與 `--mcp-config`，不讀取也不詢問核准）；設定檔中的}; s{^- `AGENTS.md`、MCP 伺服器與 `--agents` 目前仍會載入。}{- `AGENTS.md` 與 `--agents` 目前仍會載入。}; s{（對應 D-174 / REQ-051 FR-051-03～08）}{（對應 D-174、SA-334 / REQ-051 FR-051-02～08）}' /home/ubuntu/Workspace/oh-my-moda-wt/SA-334-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-334-swe-ommd diff --stat docs/usage.md`，應為 3 行修改。

## 步驟 8：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-334-swe-ommd status --short`（應為 6 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-334-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-334-swe-ommd commit -m 'SA-334: safe mode 不啟動 MCP 伺服器（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-334-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-334-swe-ommd show --stat HEAD`（應為 7 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-334-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
0111fecdfc011588661579f3568da0e4b273f319

第 4 項原始輸出（commit）：
[SA-334-swe-ommd 0111fecdf] SA-334: safe mode 不啟動 MCP 伺服器（試跑）
 7 files changed, 76 insertions(+), 12 deletions(-)
 create mode 100644 oh-my-moda/crates/oh-my-moda-cli/tests/sa334_safe_mode_mcp.rs

git status --short（無輸出，乾淨）
git show --stat HEAD：7 個檔

測試狀態：未跑測試。
