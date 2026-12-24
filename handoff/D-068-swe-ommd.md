# D-068（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** D-068（Low）：stream-json 的 init 事件補 `permissionMode`，`tools` 改列實際送給模型的工具。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-068-swe-ommd`（分支 `D-068-swe-ommd`，已建好）。

## 需求
- init 事件加上 `permissionMode`，值為實際生效的權限模式（旗標優先於設定檔）。
- init 的 `tools` 取自 agent 最終登記的工具，與送給模型的清單相同；MCP 工具列在最後。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 4 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/D-068-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/d068_init_event.rs`
```
//! D-068：stream-json 的 init 事件列出生效的權限模式，以及實際送給模型的工具。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "d179_broken_settings_mcp/harness.rs"]
mod harness;

use harness::{start_stub, Sandbox};
use serde_json::{json, Value};

/// 回傳 init 事件與第一個對話請求的工具名稱（已排序）。
fn run(s: &Sandbox, args: &[&str]) -> (Value, Vec<String>) {
    let (port, bodies) = start_stub();
    let out = s.command(port).args(["-p", "go", "--output-format", "stream-json"]).args(args).output().expect("spawn ommd");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let init: Value = serde_json::from_str(stdout.lines().next().expect("沒有輸出")).unwrap();
    assert_eq!(init["subtype"], "init");
    let bodies = bodies.lock().unwrap();
    let tools = bodies.iter().find_map(|b| b["tools"].as_array()).expect("對話請求應含工具清單");
    let mut sent: Vec<String> = tools.iter().filter_map(|t| t["name"].as_str()).map(str::to_string).collect();
    sent.sort();
    (init, sent)
}

fn listed(init: &Value) -> Vec<String> {
    let mut names: Vec<String> = init["tools"].as_array().unwrap().iter().filter_map(|t| t.as_str()).map(str::to_string).collect();
    names.sort();
    names
}

#[test]
fn permission_mode_follows_the_flag_then_settings() {
    let s = Sandbox::without_servers();
    assert_eq!(run(&s, &[]).0["permissionMode"], "default");
    for mode in ["default", "acceptEdits", "plan", "auto", "dontAsk", "bypassPermissions"] {
        assert_eq!(run(&s, &["--permission-mode", mode]).0["permissionMode"], mode);
    }
    s.put("home/.claude/settings.json", json!({"permissions": {"defaultMode": "acceptEdits"}}));
    assert_eq!(run(&s, &[]).0["permissionMode"], "acceptEdits");
    assert_eq!(run(&s, &["--permission-mode", "plan"]).0["permissionMode"], "plan");
}

#[test]
fn tools_match_the_request() {
    let s = Sandbox::without_servers();
    for args in [&[][..], &["--disallowed-tools", "Bash"], &["--disable-slash-commands"]] {
        let (init, sent) = run(&s, args);
        assert_eq!(listed(&init), sent, "{args:?}");
    }
}

/// MCP 工具列在內建工具之後。
#[test]
fn mcp_tools_come_last() {
    let s = Sandbox::without_servers();
    s.put("home/.claude.json", json!({"mcpServers": {"ok": s.server("ok")}}));
    let (init, sent) = run(&s, &[]);
    assert_eq!(listed(&init), sent);
    let mcp: Vec<bool> = init["tools"].as_array().unwrap().iter().map(|t| t.as_str().unwrap().starts_with("mcp__")).collect();
    assert!(mcp.contains(&true) && mcp.is_sorted(), "{}", init["tools"]);
}
```

## 步驟 2：`/home/ubuntu/Workspace/oh-my-moda-wt/D-068-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/tools.rs`（1 處，用 Edit）

1. 舊：
```
pub(crate) fn init_tool_names(effective_tools: &[String], agent: &Agent) -> Vec<String> {
    let mut mcp: Vec<String> = agent.mcp.iter().flat_map(|m| m.tools()).map(|t| t.name()).collect();
    mcp.sort();
    effective_tools.iter().filter(|t| !t.eq_ignore_ascii_case("mcp")).cloned().chain(mcp).collect()
}
```
新：
```
/// 取自 agent 最終登記的工具，與送給模型的清單相同（D-068）。
pub(crate) fn init_tool_names(agent: &Agent) -> Vec<String> {
    let mut names: Vec<String> = agent.tools.values().map(|t| t.name().to_string()).collect();
    names.sort_by_key(|name| (name.starts_with("mcp__"), name.clone()));
    names
}
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/D-068-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/commands/default.rs`（1 處，用 Edit）

1. 舊：
```
                "tools": crate::tools::init_tool_names(&effective_tools, &print_agent),
```
新：
```
                "tools": crate::tools::init_tool_names(&print_agent), "permissionMode": print_agent.plan_mode.get(),
```

## 步驟 4：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 'BEGIN{$n=chr(10)} s{^### --no-chrome 選項}{### stream-json 的 init 事件（D-068）$n${n}`ommd -p --output-format stream-json` 的第一行是 `init` 事件。v0.11.0 起（尚未出版）：$n$n- `permissionMode`：生效的權限模式，值為 `default`、`acceptEdits`、`plan`、`auto`、`dontAsk` 或 `bypassPermissions`。之前的版本沒有這個欄位。$n- `tools`：實際送給模型的工具名稱，MCP 工具列在最後。之前的版本只列出部分內建工具，名稱也可能與實際不同。$n$n（對應 D-068）$n$n### --no-chrome 選項}' /home/ubuntu/Workspace/oh-my-moda-wt/D-068-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-068-swe-ommd diff --stat docs/usage.md`，應為 9 行新增。沒有輸出就是沒有改到：核對路徑是 worktree 根目錄下的 `docs/usage.md`（不是 `oh-my-moda/docs/usage.md`）後重做，修好之前不要提交。

## 步驟 5：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-068-swe-ommd status --short`（應為 3 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-068-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-068-swe-ommd commit -m 'D-068: init 事件補權限模式與實際工具清單（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-068-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-068-swe-ommd show --stat HEAD`（應為 4 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/D-068-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
commit: 8083802d0464d72fc33e998c1dafa61b5dcf4af3
第 4 項原始輸出：
git status --short（無輸出，已乾淨）
git show --stat HEAD：
commit 8083802d0464d72fc33e998c1dafa61b5dcf4af3
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 05:53:36 2026 +0800

    D-068: init 事件補權限模式與實際工具清單（試跑）

 docs/usage.md                                      |  9 ++++
 .../crates/oh-my-moda-cli/src/commands/default.rs  |  2 +-
 oh-my-moda/crates/oh-my-moda-cli/src/tools.rs      | 10 ++--
 .../crates/oh-my-moda-cli/tests/d068_init_event.rs | 62 ++++++++++++++++++++++
 4 files changed, 77 insertions(+), 6 deletions(-)
測試：未跑測試
