# SA-334-2（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-334（Medium）的第二部分：`CLAUDE_CODE_SAFE_MODE` 與停用 `--agents`（REQ-051 FR-051-01、02，AC-051-03、11）。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-334-2-swe-ommd`（分支 `SA-334-2-swe-ommd`，已建好）。

## 需求
- `CLAUDE_CODE_SAFE_MODE` 為 `1`、`true`、`yes`、`on`（不分大小寫）時等同 `--safe-mode`；其他值不啟用。啟用後，子程序的環境含 `CLAUDE_CODE_SAFE_MODE=1`。
- safe mode 不讀取也不驗證 `--agents`；該檔案仍登記為受保護路徑（D-135）。
- 不做：`AGENTS.md`、設定檔 `env` 內的 `CLAUDE_CODE_SAFE_MODE`（D-145）、背景工作階段重啟；MCP 已在第一部分做過。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 6 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-334-2-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/args/safe_mode.rs`
```
//! SA-334（REQ-051 FR-051-01、02）：safe mode 的啟用與命令列自訂項目的停用。

use super::Args;

const SAFE_MODE_ENV: &str = "CLAUDE_CODE_SAFE_MODE";

/// `1`、`true`、`yes`、`on`（不分大小寫）啟用；其他值不啟用。
fn is_on(value: &str) -> bool {
    ["1", "true", "yes", "on"].iter().any(|on| value.eq_ignore_ascii_case(on))
}

/// 環境變數與 `--safe-mode` 效果相同；啟用後子程序也會得到 `CLAUDE_CODE_SAFE_MODE=1`。
/// 須在建立任何執行緒之前呼叫。
pub(crate) fn enable_from_env(args: &mut Args) {
    args.safe_mode |= std::env::var(SAFE_MODE_ENV).is_ok_and(|value| is_on(&value));
    if args.safe_mode {
        // SAFETY: tokio runtime 與其他執行緒啟動前呼叫，環境變數不會被並行存取。
        unsafe { std::env::set_var(SAFE_MODE_ENV, "1") };
    }
}

/// safe mode 不讀取也不驗證 `--agents`。須在登記受保護路徑（D-135）之後呼叫，
/// 該檔案在 safe mode 才會照樣受保護。
pub(crate) fn drop_disabled_flags(args: &mut Args) {
    if args.safe_mode {
        args.agents = None;
    }
}
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-334-2-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/sa334_safe_mode_env.rs`
```
//! SA-334（REQ-051 AC-051-03、11）：`CLAUDE_CODE_SAFE_MODE` 與 `--safe-mode` 等效；safe mode 不驗證 `--agents`。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "d179_broken_settings_mcp/harness.rs"]
mod harness;

use harness::{start_stub, Sandbox};
use serde_json::json;
use std::process::Output;

const NOTICE: &str = "Safe mode:";

fn run(s: &Sandbox, env: Option<&str>, args: &[&str]) -> Output {
    let (port, _) = start_stub();
    let mut cmd = s.command(port);
    if let Some(value) = env {
        cmd.env("CLAUDE_CODE_SAFE_MODE", value);
    }
    cmd.args(args).args(["-p", "go"]).output().expect("spawn ommd")
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn env_values_that_enable_safe_mode() {
    let s = Sandbox::without_servers();
    for value in ["1", "true", "TRUE", "yes", "on"] {
        let out = run(&s, Some(value), &[]);
        assert!(out.status.success() && stderr(&out).contains(NOTICE), "{value:?} {}", stderr(&out));
    }
    for value in [None, Some(""), Some("0"), Some("false"), Some("2")] {
        let out = run(&s, value, &[]);
        assert!(out.status.success() && !stderr(&out).contains(NOTICE), "{value:?} {}", stderr(&out));
    }
}

/// 子程序（此處為 managed hook）得到 `CLAUDE_CODE_SAFE_MODE=1`，不論以旗標或其他寫法啟用。
#[test]
fn child_processes_see_the_variable() {
    let s = Sandbox::without_servers();
    let seen = s.path("seen");
    let command = format!("echo '['$CLAUDE_CODE_SAFE_MODE']' > '{seen}'");
    let hook = json!([{"hooks": [{"type": "command", "command": command}]}]);
    s.put("managed.json", json!({"hooks": {"Stop": hook}}));
    let cases: [(Option<&str>, &[&str], &str); 4] =
        [(None, &[], "[]"), (None, &["--safe-mode"], "[1]"), (Some("0"), &["--safe-mode"], "[1]"), (Some("yes"), &[], "[1]")];
    for (env, args, expected) in cases {
        let out = run(&s, env, args);
        let text = std::fs::read_to_string(&seen).unwrap_or_default();
        assert_eq!(text.trim(), expected, "{env:?} {args:?} {}", stderr(&out));
        std::fs::remove_file(&seen).unwrap();
    }
}

#[test]
fn invalid_agents_flag_is_not_validated_in_safe_mode() {
    let s = Sandbox::without_servers();
    let normal = run(&s, None, &["--agents", "{bad"]);
    assert_eq!(normal.status.code(), Some(1), "對照：一般模式應結束 {}", stderr(&normal));
    let safe = run(&s, None, &["--safe-mode", "--agents", "{bad"]);
    assert_eq!(safe.status.code(), Some(0), "{}", stderr(&safe));
}
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-334-2-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/args.rs`（3 處，用 Edit）

1. 舊：
```
mod plugin;
mod subagent;
```
新：
```
mod plugin;
pub(crate) mod safe_mode;
mod subagent;
```

2. 舊：
```
managed 政策、權限規則、模型與其他一般設定照常生效。
```
新：
```
managed 政策、權限規則、模型與其他一般設定照常生效。環境變數 `CLAUDE_CODE_SAFE_MODE=1` 效果相同。
```

3. 舊：
```
自訂輸出樣式、狀態列）；managed
```
新：
```
自訂輸出樣式、狀態列、--agents）；managed
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-334-2-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/setup.rs`（2 處，用 Edit）

1. 舊：
```
pub(crate) fn apply_config(args: &mut Args) {
```
新：
```
pub(crate) fn apply_config(args: &mut Args) {
    crate::args::safe_mode::enable_from_env(args);
```

2. 舊：
```
    register_protected_paths(args);
}
```
新：
```
    register_protected_paths(args);
    crate::args::safe_mode::drop_disabled_flags(args);
}
```

## 步驟 5：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-334-2-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/setup/safe_mode_notice.rs`（4 處，用 Edit）

1. 舊：
```
MCP、AGENTS.md、`--agents` 的停用屬 SA-334）
```
新：
```
`--agents` 在 `args/safe_mode.rs`；MCP、AGENTS.md 的停用屬 SA-334）
```

2. 舊：
```
custom output styles, status line)
```
新：
```
custom output styles, status line, --agents)
```

3. 舊：
```
AGENTS.md, MCP servers, --agents.
```
新：
```
AGENTS.md, MCP servers.
```

4. 舊：
```
Restart without --safe-mode to turn it off.
```
新：
```
To turn it off, restart without --safe-mode and with CLAUDE_CODE_SAFE_MODE unset.
```

## 步驟 6：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 'BEGIN{$n=chr(10)} s{^- `AGENTS.md`、MCP 伺服器與 `--agents` 目前仍會載入。}{- `AGENTS.md` 與 MCP 伺服器目前仍會載入。$n- 環境變數 `CLAUDE_CODE_SAFE_MODE` 為 `1`、`true`、`yes` 或 `on`（不分大小寫）時，效果與 `--safe-mode` 相同；其他值不啟用。啟用後，子程序也會得到 `CLAUDE_CODE_SAFE_MODE=1`（SA-334）。}; s{設定檔中的 `keybindings`；自訂輸出樣式。}{設定檔中的 `keybindings`；自訂輸出樣式；`--agents`（不讀取也不驗證）。}' /home/ubuntu/Workspace/oh-my-moda-wt/SA-334-2-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-334-2-swe-ommd diff --stat docs/usage.md`，應為 2 行修改、1 行新增。

## 步驟 7：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-334-2-swe-ommd status --short`（應為 4 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-334-2-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-334-2-swe-ommd commit -m 'SA-334: 支援 CLAUDE_CODE_SAFE_MODE，safe mode 停用 --agents（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-334-2-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-334-2-swe-ommd show --stat HEAD`（應為 6 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-334-2-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply

SA-334-2 試跑已完成（未跑測試）。

Commit hash：e5415e1ff5108192e6b5df086513e868b0c37e79（分支 SA-334-2-swe-ommd）

第 4 項原始輸出：
- `git status --short`：無輸出（工作樹乾淨）
- `git show --stat HEAD`：6 個檔，104 insertions(+), 7 deletions(-)：
  docs/usage.md | 5 +-
  oh-my-moda/crates/oh-my-moda-cli/src/args.rs | 3 +-
  .../args/safe_mode.rs | 28 +++++
  .../setup.rs | 2 +
  .../setup/safe_mode_notice.rs | 8 +--
  .../tests/sa334_safe_mode_env.rs | 65 +++++++

說明：此為試跑，未跑 cargo test，未 push、不寫合併單、不開 PR、不改 backlog/changelog、不通知 lead/platform。

