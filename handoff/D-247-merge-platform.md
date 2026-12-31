**Task ID:** D-247
**PR:** #1107 https://github.com/wusung/oh-my-moda/pull/1107
**分支：** D-247-swe-20262786
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-247-swe-20262786
**Head：** b5b095028d1518e064c5a4d57639e47343438161
**標題：** 執行期間的警告不再接在工具進度列後面
**開立：** task_pr.py 2026-12-31 22:07:19（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-247
**分支:** D-247-swe-20262786

## 問題

互動模式執行工具時，畫面有一列進度（`⠴ Agent (10s)`）。這時印出的警告（例如子代理的 hook 警告）會接在進度列的後面，兩段文字連在同一列。

## 改動

- agent 與 hooks 在回合中印出的警告改用 `terminal_output::print`。文字不變，仍輸出到 stderr。
- 互動模式印出警告前先清掉進度列，印出期間不重畫進度列（`progress_line::print_above`）。
- `-p` 的輸出不變。
- 只在啟動時或 `-p` 印出的訊息維持原樣，清單與理由在 `docs/notes/swe/D-247.md`。

## 測試

`d247_` 在 PTY 上執行 ommd，讓子代理的 hook 在 `Agent` 進度列顯示期間印出警告，並檢查警告自成一列、只出現一次，輸入中的草稿保留。改動前這一項失敗（GitHub run 52972467582）。

Commit `b5b095028`：

- oh-my-moda-ui `--lib`：86 項通過（run 52976361414）
- oh-my-moda-hooks `--lib`：238 項通過（run 52976602841）
- oh-my-moda-agent `--lib`：1668 項通過（run 52976840798）
- oh-my-moda-cli `d247_`：2 項通過（run 52977137581）
- oh-my-moda-cli `d163_`：7 項通過（run 52977367420）
- oh-my-moda-cli `d215_`：9 項通過（run 52977688979）
- oh-my-moda-cli `d236_`：8 項通過（run 52978061847）
- oh-my-moda-cli `d252_`：9 項通過（run 52978371722）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

