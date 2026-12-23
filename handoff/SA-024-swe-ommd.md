# SA-024（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-024（Low）：`--chrome`／`--no-chrome` 旗標相容（REQ-024 FR-024-01～05）。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-024-swe-ommd`（分支 `SA-024-swe-ommd`，已建好）。

## 需求
- 兩個旗標照樣接受，不改變工具、輸出與結束碼，也不顯示訊息；`--help` 說明改為 Claude in Chrome 並註明沒有效果。
- `--chrome` 加除錯模式時，記錄一行原因（類別 `chrome`）；移除沒有呼叫端的 `chrome_enabled()`。
- 不做：瀏覽器整合、`/chrome` 斜線指令。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 5 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-024-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/sa024_chrome.rs`
```
//! SA-024（REQ-024 AC-024-01～04、06）：`--chrome`、`--no-chrome` 只為相容而接受，不改變任何行為。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "d179_broken_settings_mcp/harness.rs"]
mod harness;

use harness::{start_stub, Sandbox, Ui};
use serde_json::Value;

const REASON: &str = "--chrome ignored: Claude in Chrome";

/// 以 `-p` 執行；回傳結束碼、`system/init` 的工具、送給模型的工具名稱與 stderr。
fn print(s: &Sandbox, args: &[&str]) -> (Option<i32>, Value, Vec<String>, String) {
    let (port, bodies) = start_stub();
    let mut cmd = s.command(port);
    let out = cmd.args(args).args(["-p", "hi", "--output-format", "stream-json", "--verbose"]).output().expect("spawn ommd");
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let events = stdout.lines().filter_map(|line| serde_json::from_str::<Value>(line).ok());
    let init = events.into_iter().find(|e| e["subtype"] == "init").expect("應有 system/init");
    let bodies = bodies.lock().unwrap();
    let tools = bodies.iter().find_map(|b| b["tools"].as_array()).expect("對話請求應含工具清單");
    let names = tools.iter().filter_map(|t| t["name"].as_str()).map(str::to_string).collect();
    (out.status.code(), init["tools"].clone(), names, String::from_utf8_lossy(&out.stderr).into_owned())
}

#[test]
fn flags_change_nothing_in_print_mode() {
    let s = Sandbox::without_servers();
    let plain = print(&s, &[]);
    assert_eq!(plain.0, Some(0), "{}", plain.3);
    for args in [&["--chrome"][..], &["--no-chrome"], &["--chrome", "--no-chrome"]] {
        let got = print(&s, args);
        assert_eq!((got.0, &got.1, &got.2), (plain.0, &plain.1, &plain.2), "{args:?} {}", got.3);
        assert!(!got.3.to_lowercase().contains("chrome"), "{args:?} {}", got.3);
    }
}

#[test]
fn interactive_session_starts_without_a_message() {
    let s = Sandbox::without_servers();
    let screen = s.session(Ui::Tui, &["--chrome"]).stderr;
    assert!(!screen.to_lowercase().contains("chrome"), "{screen}");
}

/// 只有 `--chrome` 會在除錯紀錄留下一行原因，並可用類別 `chrome` 過濾。
#[test]
fn debug_log_explains_why_chrome_is_ignored() {
    let s = Sandbox::without_servers();
    let cases: [(&[&str], usize); 4] =
        [(&["--chrome"], 1), (&["--chrome", "--debug=chrome"], 1), (&["--chrome", "--debug=mcp"], 0), (&["--no-chrome"], 0)];
    for (i, (args, count)) in cases.into_iter().enumerate() {
        let log = s.path(&format!("debug-{i}.log"));
        print(&s, &[args, &["--debug-file", &log]].concat());
        let text = std::fs::read_to_string(&log).unwrap_or_default();
        assert_eq!(text.matches(REASON).count(), count, "{args:?} {text}");
    }
}

#[test]
fn help_says_the_flags_have_no_effect() {
    let out = Sandbox::without_servers().cli(&["--help"]);
    let help = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(help.contains("Turn on Claude in Chrome (not available with moda; accepted for compatibility, no effect)"), "{help}");
    assert!(help.contains("Turn off Claude in Chrome (accepted for compatibility, no effect)"), "{help}");
    assert!(!help.contains("browser UI"), "{help}");
}
```

## 步驟 2：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-024-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/args.rs`（3 處，用 Edit）

1. 舊：
```
    /// Enable Chrome browser UI (on by default when Chrome integration is available).
```
新：
```
    /// Turn on Claude in Chrome (not available with moda; accepted for compatibility, no effect)
```

2. 舊：
```
    /// Do not launch or connect to the Chrome browser UI; keep the session in
    /// terminal mode. Takes precedence over `--chrome` when both are given
    /// (REQ-058 / AC-058-02).
    #[arg(long, action = clap::ArgAction::SetTrue)]
```
新：
```
    /// Turn off Claude in Chrome (accepted for compatibility, no effect)
    #[arg(long, action = clap::ArgAction::SetTrue)]
    #[allow(dead_code)]
```

3. 舊：
```
impl Args {
    /// `--no-chrome` wins over `--chrome` when both are present (REQ-058 / FR-058-02).
    #[allow(dead_code)]
    pub(crate) fn chrome_enabled(&self) -> bool {
        self.chrome && !self.no_chrome
    }
}
```
新：整行刪除，不留空行。

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-024-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/setup.rs`（1 處，用 Edit）

1. 舊：
```
cwd={cwd}; debug filter: {}", crate::ommd_version(), cfg.filter.describe())
    });
```
新：
```
cwd={cwd}; debug filter: {}", crate::ommd_version(), cfg.filter.describe())
    });
    if args.chrome {
        debug::log("chrome", "--chrome ignored: Claude in Chrome requires a claude.ai login; not supported by ommd"); // SA-024
    }
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-024-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/no_chrome.rs`（4 處，用 Edit）

1. 舊：
```
//! Integration tests for REQ-058 / AC-058-01..03 (`--no-chrome` option).
//!
//! The codebase has no Chrome browser UI launch path, so "not launching Chrome"
//! is the default behaviour; these tests cover clap parsing and the
//! `--chrome`/`--no-chrome` precedence rule. `--version` short-circuits before
//! any model/network access, so no endpoint is required.
```
新：
```
//! REQ-024 FR-024-01: `--chrome`／`--no-chrome` are accepted for compatibility and have
//! no effect. These tests cover clap parsing only (`--version` needs no endpoint);
//! behaviour is covered by `sa024_chrome.rs`.
```

2. 舊：
```
/// AC-058-01: `--no-chrome` is accepted by clap as a startup option.
```
新：
```
/// `--no-chrome` is accepted by clap as a startup option.
```

3. 舊：
```
/// AC-058-02: `--chrome --no-chrome` is accepted together (no clap rejection)
/// and `--no-chrome` takes precedence.
```
新：
```
/// `--chrome --no-chrome` is accepted together (no clap rejection).
```

4. 舊：
```
/// AC-058-03 / NFR-058-03: without any option, behaviour is unchanged.
```
新：
```
/// Without any option, behaviour is unchanged.
```

## 步驟 5：usage
用 Bash 依序執行下列 2 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 's{^### --no-chrome 選項.*}{### --chrome 與 --no-chrome（SA-024）}; s{^`ommd`（`claude`）啟動參數新增 `--no-chrome`.*}{ommd 接受這兩個旗標，讓 Claude Code 的啟動指令可以直接沿用，但兩者都沒有效果。Claude in Chrome 需要 claude.ai 帳號登入，moda 無法使用。}; s{^- `--no-chrome`：不嘗試啟動.*}{- 可以單獨或一起使用，不會改變工具、輸出或結束碼，也不顯示訊息。}' /home/ubuntu/Workspace/oh-my-moda-wt/SA-024-swe-ommd/docs/usage.md
perl -pi -e 's{^- `--chrome --no-chrome`：同時指定時.*}{- 使用 `--chrome` 並開啟 `--debug` 或 `--debug-file` 時，除錯訊息會記錄一行原因，類別是 `chrome`。}; s{^- 未指定選項時保持原有行為（Chrome.*}{- 需要瀏覽器自動化時，請用 `--mcp-config` 加入第三方的瀏覽器 MCP 伺服器。}; s{^（對應 SA-058 / REQ-058）}{（對應 SA-024 / REQ-024）}; s{目前的類別有 `startup`、`hooks`、`mcp`。}{目前的類別有 `startup`、`hooks`、`mcp`、`chrome`。}' /home/ubuntu/Workspace/oh-my-moda-wt/SA-024-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-024-swe-ommd diff --stat docs/usage.md`，應為 7 行修改。

## 步驟 6：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-024-swe-ommd status --short`（應為 4 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-024-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-024-swe-ommd commit -m 'SA-024: --chrome、--no-chrome 改為相容旗標（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-024-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-024-swe-ommd show --stat HEAD`（應為 5 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-024-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
commit 4f2eb3e0d2ce421b2e5aad04937ae0e65473bcc1；status --short：無輸出；show --stat：5 個檔（docs/usage.md、args.rs、setup.rs、no_chrome.rs、sa024_chrome.rs）；未跑測試
