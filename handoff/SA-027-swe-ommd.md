# SA-027（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-027（Medium）的一部分：`--disable-slash-commands` 時互動模式照常啟動，斜線指令不執行（REQ-027 FR-027-01、05、08）。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-027-swe-ommd`（分支 `SA-027-swe-ommd`，已建好）。

## 需求
- 加上旗標時，互動模式照常啟動，不再以結束碼 2 結束。
- 輸入 `/名稱` 印 `Unknown command: /名稱`，有參數時再印 `Args from unknown skill: <參數>`；不執行也不送模型。
- `--help` 改為 `Disable all skills and commands`。
- 不做：`-p` 的內建指令、stream-json init 欄位、輸入時的 `No commands match` 提示、路徑開頭的輸入。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 8 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-027-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/interactive/disabled_commands.rs`
```
//! SA-027（REQ-027 FR-027-05）：`--disable-slash-commands` 時，`/名稱` 不執行也不送模型。

use oh_my_moda_agent::terminal_text::for_stdout;

/// `disabled` 且輸入是斜線指令時印出說明並回傳 true。
/// 第一個詞含第二個 `/` 時是路徑，照未加旗標時的方式處理。
pub(super) fn handle(disabled: bool, input: &str) -> bool {
    if !disabled || !input.starts_with('/') {
        return false;
    }
    let (name, rest) = input.split_once(char::is_whitespace).unwrap_or((input, ""));
    if name[1..].contains('/') {
        return false;
    }
    println!("Unknown command: {}", for_stdout(name));
    let rest = rest.trim();
    if !rest.is_empty() {
        println!("Args from unknown skill: {}", for_stdout(rest));
    }
    true
}
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-027-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/sa027_disable_slash_commands.rs`
```
//! SA-027（REQ-027 AC-027-05、07）：`--disable-slash-commands` 時互動模式照常啟動，斜線指令不執行。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "d179_broken_settings_mcp/harness.rs"]
mod harness;

use harness::{start_stub, Sandbox};
use std::io::Write;
use std::process::Stdio;

/// 以初始訊息 `hello` 進入互動模式，再逐行送出 `lines`；回傳 stdout 與送給模型的對話請求數。
fn session(flags: &[&str], lines: &str) -> (String, usize) {
    let s = Sandbox::without_servers();
    let (port, bodies) = start_stub();
    let mut cmd = s.command(port);
    cmd.args(flags).arg("hello").env("OMMD_TRUST_WORKSPACE", "1");
    let mut child = cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().expect("spawn ommd");
    child.stdin.take().unwrap().write_all(lines.as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
    let sent = bodies.lock().unwrap().iter().filter(|b| b["messages"].is_array()).count();
    (String::from_utf8_lossy(&out.stdout).into_owned(), sent)
}

const LINES: &str = "/help
/ycmd hi
/model
/exit
exit
";

#[test]
fn commands_are_unknown_and_not_sent() {
    let (stdout, sent) = session(&["--disable-slash-commands"], LINES);
    for name in ["/help", "/ycmd", "/model", "/exit"] {
        let line = format!("Unknown command: {name}");
        assert!(stdout.lines().any(|l| l.ends_with(&line)), "缺 {line}：{stdout}");
    }
    assert!(stdout.contains("Args from unknown skill: hi"), "{stdout}");
    assert_eq!(sent, 1, "只有 hello 送給模型：{stdout}");
}

/// 對照：不加旗標時內建指令照常執行。
#[test]
fn commands_run_without_the_flag() {
    let (stdout, sent) = session(&[], LINES);
    assert!(!stdout.contains("Unknown command: /help"), "{stdout}");
    assert!(stdout.contains("Goodbye!"), "{stdout}");
    assert_eq!(sent, 1, "{stdout}");
}
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-027-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/interactive.rs`（2 處，用 Edit）

1. 舊：
```
mod bar_input;
```
新：
```
mod bar_input;
mod disabled_commands;
```

2. 舊：
```
            if input.is_empty() {
```
新：
```
            if input.is_empty() || disabled_commands::handle(args.disable_slash_commands, input) {
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-027-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/args.rs`（1 處，用 Edit）

1. 舊：
```
    /// Disable all slash commands
```
新：
```
    /// Disable all skills and commands
```

## 步驟 5：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-027-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/commands/default.rs`（1 處，用 Edit）

1. 舊：
```
        if args.disable_slash_commands {
            crate::workspace_trust::arg_errors::slash_commands_disabled();
        }
```
新：整行刪除，不留空行。

## 步驟 6：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-027-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/workspace_trust/arg_errors.rs`（2 處，用 Edit）

1. 舊：
```
    if args.disable_slash_commands && !args.background && args.remote_control.is_none() {
        slash_commands_disabled();
    }
```
新：整行刪除，不留空行。

2. 舊：
```
/// 互動模式不能停用斜線命令。
pub(crate) fn slash_commands_disabled() -> ! {
    fail("slash commands are disabled")
}
```
新：整行刪除，不留空行。

## 步驟 7：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-027-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/d114_dialog.rs`（2 處，用 Edit）

1. 舊：
```
    let cases: [&[&str]; 6] = [
        &["--max-turns"
```
新：
```
    let cases: [&[&str]; 5] = [
        &["--max-turns"
```

2. 舊：
```
        &["--disable-slash-commands"],
```
新：整行刪除，不留空行。

## 步驟 8：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 'BEGIN{$n=chr(10)} s{^### --no-chrome 選項}{### --disable-slash-commands 旗標（SA-027）$n${n}停用這次會話的所有 skills 與斜線指令。互動模式從 v0.11.0 起可以使用（尚未出版），之前的版本會直接結束（結束碼 2）。$n$n- 輸入 `/名稱` 時顯示 `Unknown command: /名稱`，不執行，也不送給模型。`/exit` 與 `/quit` 也停用，請用 `exit`、`quit` 或 Ctrl+D 離開。$n- 模型不能使用 `Skill` 工具，也看不到 skills 清單。hooks、MCP 伺服器與權限規則照常。$n- `-p` 仍會執行 `/debug`、`/output-style` 與 `/permissions`，其他以 `/` 開頭的內容會當成一般訊息送給模型。$n$n（對應 SA-027 / REQ-027）$n$n### --no-chrome 選項}' /home/ubuntu/Workspace/oh-my-moda-wt/SA-027-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-027-swe-ommd diff --stat docs/usage.md`，應為 10 行新增。

## 步驟 9：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-027-swe-ommd status --short`（應為 6 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-027-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-027-swe-ommd commit -m 'SA-027: --disable-slash-commands 時互動模式照常啟動（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-027-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-027-swe-ommd show --stat HEAD`（應為 8 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-027-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
d638c8247fc4d7abc26959e736117a945027cfaa

第 4 項原始輸出：
=== status ===
=== show --stat ===
commit d638c8247fc4d7abc26959e736117a945027cfaa
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 03:15:22 2026 +0800

    SA-027: --disable-slash-commands 時互動模式照常啟動（試跑）

 docs/usage.md                                      | 10 +++++
 oh-my-moda/crates/oh-my-moda-cli/src/args.rs       |  2 +-
 .../crates/oh-my-moda-cli/src/commands/default.rs  | 3 --
 .../crates/oh-my-moda-cli/src/interactive.rs       | 3 +-
 .../src/interactive/disabled_commands.rs           | 21 ++++++++++
 .../src/workspace_trust/arg_errors.rs              | 9 +----
 .../crates/oh-my-moda-cli/tests/d114_dialog.rs     | 3 +-
 .../tests/sa027_disable_slash_commands.rs          | 46 ++++++++++++++++++++++
 8 files changed, 82 insertions(+), 15 deletions(-)

未跑測試
