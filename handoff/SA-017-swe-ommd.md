# SA-017（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-017（High）的一部分：`--tools` 真正限制內建工具，主會話與子代理都適用（REQ-016-tools FR-016-01、05、06、08、10）。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-017-swe-ommd`（分支 `SA-017-swe-ommd`，已建好）。

## 需求
- `-p` 與互動模式加 `--tools <清單>` 時，送給模型的請求只有清單內的內建工具；子代理也不能使用清單外的工具。
- MCP 工具不受影響；`--tools default` 等於不指定。
- 不做：空字串與未知名稱改為靜默忽略、小寫名稱的淘汰提示、init 事件的名稱、`default` 與其他名稱混用、`session`／`plugin` 等子命令。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 8 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-017-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/tools/cli_tools.rs`
```
//! SA-017（REQ-016-tools FR-016-01、06、08、10）：`--tools` 限制模型拿得到的內建工具。

use oh_my_moda_agent::Agent;
use oh_my_moda_config::removed_tools::replace_fs;
use oh_my_moda_config::settings::Settings;

/// 實際要限制的清單；沒有 `--tools` 或含 `default` 時不限制。
fn restriction(tools: Option<&Vec<String>>) -> Option<&Vec<String>> {
    tools.filter(|list| !list.iter().any(|t| t.eq_ignore_ascii_case("default")))
}

/// 命令列名稱與登記名稱的比對鍵：`enter_plan_mode` 與 `EnterPlanMode` 視為相同。
fn key(name: &str) -> String {
    name.replace('_', "").to_ascii_lowercase()
}

/// 把 `--tools` 併入設定（優先於設定檔的 `tools`）；子代理沿用同一份設定，因此一併受限。
pub(crate) fn merge_into(mut settings: Settings, tools: Option<&Vec<String>>) -> Settings {
    if tools.is_some() {
        settings.tools = restriction(tools).cloned();
    }
    settings
}

/// 移除主會話中不在 `--tools` 清單的內建工具；MCP 工具不受影響。須在所有工具登記後呼叫。
pub(crate) fn keep_listed(agent: &mut Agent, tools: Option<&Vec<String>>) {
    let Some(tools) = restriction(tools) else { return };
    let listed: Vec<String> = replace_fs(tools).iter().map(|t| key(t)).collect();
    let mcp: Vec<String> = agent.mcp.iter().flat_map(|m| m.tools()).map(|t| t.name()).collect();
    agent.tools_mut().retain(|name, _| mcp.contains(name) || listed.contains(&key(name)));
}
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-017-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/sa017_tools_flag.rs`
```
//! SA-017（REQ-016-tools AC-016-02、03、09）：`--tools` 只留下列出的內建工具，以送給模型的請求為準。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "d179_broken_settings_mcp/harness.rs"]
mod harness;

use harness::{start_stub, Sandbox};
use serde_json::json;
use std::io::Write;
use std::process::Stdio;

/// 送出訊息 `hello`，回傳第一個對話請求的工具名稱（小寫、排序）。
fn tools(s: &Sandbox, print: bool, flags: &[&str]) -> Vec<String> {
    let (port, bodies) = start_stub();
    let mut cmd = s.command(port);
    cmd.args(flags).env("OMMD_TRUST_WORKSPACE", "1");
    cmd.args(if print { &["-p", "hello"][..] } else { &["hello"] });
    let mut child = cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().expect("spawn ommd");
    let input: &[u8] = if print { b"" } else { b"/exit" };
    child.stdin.take().unwrap().write_all(input).unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let bodies = bodies.lock().unwrap();
    let list = bodies.iter().find(|b| b["messages"].is_array()).expect("應有對話請求")["tools"].as_array().cloned();
    let mut names: Vec<String> = list.iter().flatten().filter_map(|t| t["name"].as_str()).map(str::to_lowercase).collect();
    names.sort();
    names
}

#[test]
fn only_listed_tools_are_offered() {
    let s = Sandbox::without_servers();
    for print in [true, false] {
        assert_eq!(tools(&s, print, &["--tools", "Bash,Read"]), ["bash", "read"], "print={print}");
        assert_eq!(tools(&s, print, &["--tools", "Bash,Read", "--disallowed-tools", "Bash"]), ["read"], "print={print}");
        assert_eq!(tools(&s, print, &["--tools", "Read", "--allowed-tools", "Bash"]), ["read"], "print={print}");
    }
}

/// 命令列優先於設定檔的 `tools`；`default` 等於沒有限制。
#[test]
fn default_is_the_same_as_no_flag() {
    let s = Sandbox::without_servers();
    for print in [true, false] {
        let plain = tools(&s, print, &[]);
        assert!(plain.contains(&"write".to_string()), "print={print} {plain:?}");
        assert_eq!(tools(&s, print, &["--tools", "default"]), plain, "print={print}");
    }
}

#[test]
fn mcp_tools_are_kept() {
    let s = Sandbox::without_servers();
    s.put("mcp.json", json!({"mcpServers": {"ok": s.server("ok")}}));
    let config = s.path("mcp.json");
    for print in [true, false] {
        let names = tools(&s, print, &["--tools", "Read", "--mcp-config", &config]);
        assert!(names.iter().any(|n| n.starts_with("mcp__ok__")), "print={print} {names:?}");
        assert!(names.contains(&"read".to_string()) && !names.contains(&"bash".to_string()), "print={print} {names:?}");
    }
}
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-017-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/tools.rs`（2 處，用 Edit）

1. 舊：
```
use uuid::Uuid;
```
新：
```
use uuid::Uuid;

pub(crate) mod cli_tools;
```

2. 舊：
```
pub(crate) fn apply_skill_flags(agent: &mut Agent, args: &Args) {
```
新：
```
pub(crate) fn apply_skill_flags(agent: &mut Agent, args: &Args) {
    cli_tools::keep_listed(agent, args.tools.as_ref()); // SA-017：其他內建工具也只留清單內的
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-017-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/commands/default.rs`（1 處，用 Edit）

1. 舊：
```
with_tool_rules(print_settings, &args
```
新：
```
with_tool_rules(crate::tools::cli_tools::merge_into(print_settings, args.tools.as_ref()), &args
```

## 步驟 5：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-017-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/interactive.rs`（1 處，用 Edit）

1. 舊：
```
with_tool_rules(settings, &args
```
新：
```
with_tool_rules(crate::tools::cli_tools::merge_into(settings, args.tools.as_ref()), &args
```

## 步驟 6：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-017-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/d084_subagent_tools.rs`（1 處，用 Edit）

1. 舊：
```
#[test]
fn tool_denied_in_parent_session_stays_unavailable() {
```
新：
```
/// SA-017：主會話的 `--tools` 也限制子代理。
#[test]
fn tool_not_in_parent_tools_flag_stays_unavailable() {
    let run = delegate("reviewer", Some(json!(["Read", "Bash"])), &["--tools", "read,agent"], json!({}));
    assert_eq!(tool_names(&run.requests[1]), ["read"]);
    assert_bash_blocked(&run);
}

#[test]
fn tool_denied_in_parent_session_stays_unavailable() {
```

## 步驟 7：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-017-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/args.rs`（1 處，用 Edit）

1. 舊：
```
    /// --tools flag：要開放的內建工具清單；`std::vec::Vec<String>`（clap derive 將 `Vec<T>` 視為多值，見 parse_tools，REL-v0.1.4）。
```
新：
```
    /// 只提供列出的內建工具（逗號或空白分隔），主會話與子代理都適用；`default` 為全部。MCP 工具不受影響。
    // `std::vec::Vec<String>`：clap derive 將 `Vec<T>` 視為多值，見 parse_tools（REL-v0.1.4）。
```

## 步驟 8：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 'BEGIN{$n=chr(10)} s{^### --no-chrome 選項}{### --tools 旗標（SA-017）$n${n}只提供列出的內建工具，例如 `ommd -p 說明這個專案 --tools Read,Grep`。$n$n- 其他內建工具不會提供給模型，也不會執行。`-p`、互動模式與子代理都適用。$n- v0.11.0 起生效（尚未出版）。之前的版本仍會提供其他工具，不能當成限制；需要限制時請用 `--disallowed-tools`。$n- 名稱以逗號或空白分隔，不分大小寫。`--tools default` 等於不指定。$n- MCP 工具不受影響，要移除時用 `--disallowed-tools`。$n- 空字串或不認得的名稱會回報錯誤，結束碼 2。$n$n（對應 SA-017 / REQ-016-tools）$n$n### --no-chrome 選項}' /home/ubuntu/Workspace/oh-my-moda-wt/SA-017-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-017-swe-ommd diff --stat docs/usage.md`，應為 12 行新增。

## 步驟 9：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-017-swe-ommd status --short`（應為 6 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-017-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-017-swe-ommd commit -m 'SA-017: --tools 只提供列出的內建工具（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-017-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-017-swe-ommd show --stat HEAD`（應為 8 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-017-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
fb3fa7335858395ef12a4532247a0615e7397101
git status --short：無輸出（工作樹乾淨）
git show --stat HEAD：8 files changed, 120 insertions(+), 3 deletions(-)
未跑測試


## 退回修正 1
檢查 commit fb3fa7335 發現兩個錯誤。依序用 Bash 逐字執行，每項貼原始輸出。

1. 互動模式漏掉 `with_tool_rules`，會讓 `--disallowed-tools` 失效。執行：
```
perl -pi -e 's{Arc::new[(]crate::tools::cli_tools::merge_into[(]settings, args.tools.as_ref[(][)][)][)]; // REQ-013}{Arc::new(crate::tools::with_tool_rules(crate::tools::cli_tools::merge_into(settings, args.tools.as_ref()), &args.allowed_tools, &args.disallowed_tools)); // REQ-013}' /home/ubuntu/Workspace/oh-my-moda-wt/SA-017-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/interactive.rs
```
2. 測試檔第 217、218 行的引號前多了反斜線，無法編譯。執行：
```
perl -pi -e 'BEGIN{$b=chr(92)} if ($. == 217 || $. == 218) { while (index($_, $b) >= 0) { substr($_, index($_, $b), 1) = q{} } }' /home/ubuntu/Workspace/oh-my-moda-wt/SA-017-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/d084_subagent_tools.rs
```
3. 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-017-swe-ommd diff --stat`，應為 2 個檔、共 3 行修改。
4. 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-017-swe-ommd commit -am 'SA-017: 修正互動模式權限規則與測試引號（試跑）'`
5. 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-017-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-017-swe-ommd log --oneline -2`，在畫面回報結果後結束。不要跑測試，不要改其他檔案。
