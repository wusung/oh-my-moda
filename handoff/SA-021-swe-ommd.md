# SA-021（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-021（Medium）的第一步：bare 停用 hooks、不載入 AGENTS.md、環境變數（REQ-021 FR-021-01～04）。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-021-swe-ommd`（分支 `SA-021-swe-ommd`，已建好）。

## 需求
- `--bare` 不執行使用者、專案、local 層與 `--settings` 的 hooks；managed 的 hooks 照常執行。
- `--bare` 不載入自動探索的 AGENTS.md；`--add-dir` 指定的目錄除外。
- `OMMD_SIMPLE=1` 或 `CLAUDE_CODE_SIMPLE=1` 與 `--bare` 等效；啟用後兩個變數都設為 `1`，Bash 與 hook 子程序會繼承。
- 權限規則照常生效。
- 不做：skills／MCP 探索、工具上限、精簡 system prompt、背景工作。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 8 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-021-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/bare.rs`
```
//! SA-021（REQ-021 FR-021-01）：bare 模式的開關。
//!
//! 狀態只存在環境變數，因此 Bash 子程序與 hook 也會繼承。

/// 主變數在前，後者為 Claude Code 相容名稱。
const VARS: [&str; 2] = ["OMMD_SIMPLE", "CLAUDE_CODE_SIMPLE"];

fn is_on(value: &str) -> bool {
    matches!(value.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes" | "on")
}

/// 任一變數開啟即為 bare 模式。
pub fn active() -> bool {
    VARS.iter().any(|name| std::env::var(name).is_ok_and(|v| is_on(&v)))
}

/// 開啟 bare 模式：兩個變數都設為 `1`。
///
/// # Safety
/// 呼叫時不得有其他執行緒存取環境變數。
pub unsafe fn enable() {
    for name in VARS {
        unsafe { std::env::set_var(name, "1") };
    }
}
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-021-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/sa021_bare.rs`
```
//! SA-021（REQ-021 AC-021-01、03、04、08、09）：bare 停用 hooks、不載入記憶檔，並設定環境變數。
#![cfg(target_os = "linux")]

mod d196_support;
#[allow(dead_code)]
#[path = "d179_broken_settings_mcp/harness.rs"]
mod harness;

use d196_support::Case;
use harness::{start_stub, Sandbox};
use serde_json::json;

/// 使用者層有一個 PreToolUse hook，專案與使用者層各有記憶檔；模型執行一次 `printenv`。
fn case(args: &[&str]) -> Case {
    let case = Case::new("bypassPermissions").hook(&json!({})).args(args);
    case.put("work/AGENTS.md", "PROJECT-MARK");
    case.put("home/.claude/AGENTS.md", "USER-MARK");
    case.call("bash", json!({"command": "printenv OMMD_SIMPLE CLAUDE_CODE_SIMPLE > probe.txt"}))
}

fn probe(case: &Case) -> Vec<String> {
    let text = std::fs::read_to_string(case.work("probe.txt")).expect("命令應已執行");
    text.lines().map(str::to_string).collect()
}

#[test]
fn bare_skips_hooks_and_memory_files() {
    let bare = case(&["--bare"]);
    let request = bare.run().requests[0].to_string();
    assert_eq!(bare.runs(0), 0, "hook 不得執行");
    assert!(!request.contains("PROJECT-MARK") && !request.contains("USER-MARK"), "{request}");
    assert_eq!(probe(&bare), ["1", "1"]);
}

#[test]
fn without_bare_hooks_and_memory_files_are_used() {
    let normal = case(&[]);
    let request = normal.run().requests[0].to_string();
    assert_eq!(normal.runs(0), 1);
    assert!(request.contains("PROJECT-MARK") && request.contains("USER-MARK"), "{request}");
    assert!(probe(&normal).is_empty());
}

#[test]
fn managed_hooks_still_run() {
    let bare = case(&["--bare"]);
    let hook = json!({"type": "command", "command": "touch managed-ran"});
    let managed = json!({"hooks": {"PreToolUse": [{"matcher": "*", "hooks": [hook]}]}});
    bare.put("managed.json", &managed.to_string());
    bare.run();
    assert!(bare.exists("managed-ran"));
    assert_eq!(bare.runs(0), 0, "使用者層的 hook 不得執行");
}

/// 權限規則照常生效。
#[test]
fn deny_rules_still_apply() {
    let bare = case(&["--bare"]).permissions(json!({"deny": ["Bash(printenv *)"]}));
    let run = bare.run();
    assert!(run.result.contains("is_error"), "{}", run.result);
    assert!(!bare.exists("probe.txt"));
}

#[test]
fn either_variable_turns_bare_on() {
    for (name, value, bare) in [
        ("OMMD_SIMPLE", "1", true),
        ("CLAUDE_CODE_SIMPLE", "1", true),
        ("OMMD_SIMPLE", "0", false),
    ] {
        let s = Sandbox::without_servers();
        let marker = s.root.join("hook-ran");
        let hook = json!({"type": "command", "command": format!("touch {}", marker.display())});
        s.put("home/.claude/settings.json", json!({"hooks": {"Stop": [{"hooks": [hook]}]}}));
        s.put("home/.claude/AGENTS.md", "USER-MARK");
        let (port, bodies) = start_stub();
        let out = s.command(port).env(name, value).args(["-p", "go"]).output().expect("spawn ommd");
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        assert_eq!(marker.exists(), !bare, "{name}={value}");
        let sent = bodies.lock().unwrap().iter().any(|b| b.to_string().contains("USER-MARK"));
        assert_eq!(sent, !bare, "{name}={value}");
    }
}
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-021-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/lib.rs`（1 處，用 Edit）

1. 舊：
```
pub mod autocompact_window;
```
新：
```
pub mod autocompact_window;
pub mod bare;
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-021-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/settings/hook_policy.rs`（3 處，用 Edit）

1. 舊：
```
    AllowManagedHooksOnly,
    DisableAllHooks,
}
```
新：
```
    AllowManagedHooksOnly,
    /// bare 模式（SA-021）。
    Bare,
    DisableAllHooks,
}
```

2. 舊：
```
            HookScope::ManagedOnly(RestrictedBy::DisableAllHooks) => Some("disableAllHooks is set"),
```
新：
```
            HookScope::ManagedOnly(RestrictedBy::Bare) => Some("bare mode is on"),
            HookScope::ManagedOnly(RestrictedBy::DisableAllHooks) => Some("disableAllHooks is set"),
```

3. 舊：
```
        let scope = evaluate(&switches, &others);
```
新：
```
        let scope = match evaluate(&switches, &others) {
            HookScope::All if crate::bare::active() => HookScope::ManagedOnly(RestrictedBy::Bare),
            scope => scope,
        };
```

## 步驟 5：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-021-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/agent.rs`（1 處，用 Edit）

1. 舊：
```
    fn load_claude_md(&mut self) {
```
新：
```
    fn load_claude_md(&mut self) {
        if oh_my_moda_config::bare::active() {
            return; // SA-021：不讀取任何自動探索的記憶檔
        }
```

## 步驟 6：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-021-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/setup.rs`（1 處，用 Edit）

1. 舊：
```
    apply_debug(args);
    oh_my_moda_config::path_rules::set_session_root();
```
新：
```
    apply_debug(args);
    args.bare |= oh_my_moda_config::bare::active(); // SA-021：環境變數與旗標等效
    if args.bare {
        unsafe { oh_my_moda_config::bare::enable() }; // SAFETY: 尚未建立其他執行緒
    }
    oh_my_moda_config::path_rules::set_session_root();
```

## 步驟 7：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-021-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/args.rs`（1 處，用 Edit）

1. 舊：
```
    /// REQ-197-03: bare mode—minimal system prompt with zero extra injection.
    /// The scratchpad mechanism (directory creation, permission exemption,
    /// `OMMD_SCRATCHPAD_DIR` env, hook `scratchpad_dir` field) still operates;
    /// only the system prompt notice is omitted.
```
新：
```
    /// Minimal mode: skip hooks (except managed ones), installed plugins, and
    /// AGENTS.md auto-discovery. Permission rules still apply.
    /// Sets OMMD_SIMPLE=1 and CLAUDE_CODE_SIMPLE=1; setting either one to 1
    /// also turns this mode on. The scratchpad still works, but the system
    /// prompt does not mention it.
```

## 步驟 8：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 'BEGIN{$n=chr(10)} s{^### --no-chrome 選項}{### --bare 模式（SA-021）$n${n}`--bare` 以最少的自訂項目執行，適合在不熟悉的專案中使用。以下行為從 v0.11.0 起適用（尚未出版）：$n$n- 不執行使用者、專案、local 層與 `--settings` 的 hooks；managed 設定的 hooks 照常執行。之前的版本會執行所有 hooks。$n- 不載入自動探索的 `AGENTS.md`。以 `--add-dir` 指定的目錄除外。$n- 權限規則與模型設定照常生效。$n- 設定環境變數 `OMMD_SIMPLE=1` 或 `CLAUDE_CODE_SIMPLE=1` 與加上 `--bare` 相同。Bash 命令與 hook 執行時，這兩個變數都是 `1`。$n$n專案與使用者層的 skills、MCP 伺服器目前仍會載入，工具清單也不變。$n$n（對應 SA-021 / REQ-021）$n$n### --no-chrome 選項}' /home/ubuntu/Workspace/oh-my-moda-wt/SA-021-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-021-swe-ommd diff --stat docs/usage.md`，應為 13 行新增。

## 步驟 9：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-021-swe-ommd status --short`（應為 6 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-021-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-021-swe-ommd commit -m 'SA-021: --bare 停用 hooks 與 AGENTS.md（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-021-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-021-swe-ommd show --stat HEAD`（應為 8 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-021-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply

commit hash：8e5ff1795f45a84f3dca85d719f84f31851f0466

第 4 項原始輸出：

$ git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-021-swe-ommd status --short
（無輸出）

$ git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-021-swe-ommd show --stat HEAD
commit 8e5ff1795f45a84f3dca85d719f84f31851f0466
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 04:33:54 2026 +0800

    SA-021: --bare 停用 hooks 與 AGENTS.md（試跑）

    docs/usage.md                                      | 13 ++++
    oh-my-moda/crates/oh-my-moda-agent/src/agent.rs    |  3 +
    oh-my-moda/crates/oh-my-moda-cli/src/args.rs       |  9 +--
    oh-my-moda/crates/oh-my-moda-cli/src/setup.rs      |  4 ++
    .../crates/oh-my-moda-cli/tests/sa021_bare.rs      | 83 ++++++++++++++++++++++
    oh-my-moda/crates/oh-my-moda-config/src/bare.rs    | 25 +++++++
    oh-my-moda/crates/oh-my-moda-config/src/lib.rs     |  1 +
    .../oh-my-moda-config/src/settings/hook_policy.rs  | 8 ++-
    8 files changed, 141 insertions(+), 5 deletions(-)

測試：未跑測試。
