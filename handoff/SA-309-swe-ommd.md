# SA-309（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-309（Low）的第一步：`--vscode-insiders` 只顯示棄用提示並結束；不移除旗標與編輯器程式。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-309-swe-ommd`（分支 `SA-309-swe-ommd`，已建好）。

## 需求
- 使用 `--vscode-insiders` 時，stderr 顯示一行提示，指向 `--ide`，以結束碼 1 結束，stdout 沒有輸出，不進入編輯器。
- `-p` 模式相同，不送出請求給模型。
- `--help` 標明已棄用。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 5 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-309-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/sa309_vscode_insiders_deprecated.rs`
```
//! SA-309（REQ-107 AC-107-01）：`--vscode-insiders` 只顯示棄用提示並以 1 結束。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "d179_broken_settings_mcp/harness.rs"]
mod harness;

use harness::Sandbox;

fn check(args: &[&str]) {
    let out = Sandbox::without_servers().cli(args);
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_eq!(out.status.code(), Some(1), "{args:?} {stderr}");
    assert!(out.stdout.is_empty(), "{args:?}");
    assert_eq!(stderr.lines().count(), 1, "{args:?} {stderr}");
    assert!(stderr.contains("--vscode-insiders") && stderr.contains("--ide"), "{args:?} {stderr}");
}

#[test]
fn prints_one_notice_and_exits() {
    check(&["--vscode-insiders"]);
    check(&["--vscode-insiders", "a.txt"]);
}

/// 不會送出請求給模型。
#[test]
fn print_mode_exits_too() {
    check(&["--vscode-insiders", "-p", "hi"]);
}

#[test]
fn help_marks_the_flag_as_deprecated() {
    let out = Sandbox::without_servers().cli(&["--help"]);
    let help = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(help.contains("Deprecated: use --ide"), "{help}");
}
```

## 步驟 2：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-309-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/workspace_trust/arg_errors.rs`（1 處，用 Edit）

1. 舊：
```
/// 詢問信任之前呼叫：另含只有互動模式才會遇到的錯誤。
```
新：
```
/// 即將移除的旗標：只顯示提示並結束（SA-309）。
pub(super) fn exit_if_deprecated(args: &Args) {
    if args.vscode_insiders {
        eprintln!("Error: --vscode-insiders is deprecated and no longer opens an editor (Claude Code has no such option); use --ide instead");
        std::process::exit(1);
    }
}

/// 詢問信任之前呼叫：另含只有互動模式才會遇到的錯誤。
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-309-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/workspace_trust.rs`（1 處，用 Edit）

1. 舊：
```
pub(crate) fn at_startup(args: &Args) {
```
新：
```
pub(crate) fn at_startup(args: &Args) {
    arg_errors::exit_if_deprecated(args);
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-309-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/args.rs`（1 處，用 Edit）

1. 舊：
```
    /// Enable VS Code Insiders built-in editor
```
新：
```
    /// Deprecated: use --ide instead. Prints a notice and exits.
```

## 步驟 5：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 's{^ommd 新增 `--vscode-insiders` 旗標，.*}{**已棄用（SA-309）。** v0.12.0 起（尚未出版），使用 `--vscode-insiders` 只會在 stderr 顯示一行提示，並以結束碼 1 結束，不再開啟編輯器。請改用 `--ide`。v0.13.0 會移除這個旗標。}; s{^- `--vscode-insiders`：啟用內建編輯器功能.*}{- v0.12.0 之前的版本：開啟終端機內的編輯器。}' /home/ubuntu/Workspace/oh-my-moda-wt/SA-309-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-309-swe-ommd diff --stat docs/usage.md`，應為 2 行修改（2 新增、2 刪除）。沒有輸出就是沒有改到：核對路徑是 worktree 根目錄下的 `docs/usage.md`（不是 `oh-my-moda/docs/usage.md`）後重做，修好之前不要提交。

## 步驟 6：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-309-swe-ommd status --short`（應為 4 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-309-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-309-swe-ommd commit -m 'SA-309: --vscode-insiders 只顯示棄用提示（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-309-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-309-swe-ommd show --stat HEAD`（應為 5 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-309-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply

3b5cbdc938860b019cff408de6806856964edca6
第 4 項輸出：
(status --short：無輸出)
show --stat HEAD：
commit 3b5cbdc938860b019cff408de6806856964edca6
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 07:11:43 2026 +0800

    SA-309: --vscode-insiders 只顯示棄用提示（試跑）

 docs/usage.md                                      |  4 +--
 oh-my-moda/crates/oh-my-moda-cli/src/args.rs       |  2 +-
 .../crates/oh-my-moda-cli/src/workspace_trust.rs   |  1 +
 .../src/workspace_trust/arg_errors.rs              |  8 +++++
 .../tests/sa309_vscode_insiders_deprecated.rs      | 36 ++++++++++++++++++++++
 5 files changed, 48 insertions(+), 3 deletions(-)
未跑測試
