**Task ID:** D-154
**PR:** #1086 https://github.com/wusung/oh-my-moda/pull/1086
**分支：** D-154-swe-20262760
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-154-swe-20262760
**Head：** 05b8c2fd61dc604f7f239e838936d65d176df71e
**標題：** auto 模式說明依旗標套用後的權限模式決定
**開立：** task_pr.py 2026-12-31 16:42:31（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-154
**分支:** D-154-swe-20262760

## 問題

設定檔是 `defaultMode: auto` 時，互動模式加上 `--permission-mode bypassPermissions` 仍會印出 auto 模式的說明。實際權限模式以旗標為準，錯的只有這行文字。

## 原因

`load_settings()` 不知道 `--permission-mode`，卻依設定檔的模式印說明。互動模式另外呼叫它兩次：`--file` 下載前，以及建立斜線命令處理器時。

## 改動

- `load_settings()` 不再印 auto 說明。說明只由套用旗標之後的 `apply_mode_with_notice` 決定。
- `--file` 改用會套用旗標的 `load_cli_settings`。
- 斜線命令處理器改用主會話設定的副本，不再重新載入，也不再重複印啟動警告。
- 其他呼叫 `load_settings()` 的子命令不是改成 `DontAsk`，就是不執行工具，因此不再印這行說明。

## 測試

Commit `05b8c2fd6`：

- oh-my-moda-cli `d154_`：4 項通過（run 52932239687）
- oh-my-moda-cli `d057_`：5 項通過（run 52932551582）
- oh-my-moda-cli `d214_`：8 項通過（run 52932828850）
- oh-my-moda-cli `d070_`：2 項通過（run 52933102675）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
