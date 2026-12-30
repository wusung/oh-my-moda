**Task ID:** D-041
**PR:** #1047 https://github.com/wusung/oh-my-moda/pull/1047
**分支：** D-041-swe-20262709
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-041-swe-20262709
**Head：** 24b1e4c795b691c479f706279f491f08ade825ba
**標題：** 非互動模式的 /output-style 只接受內建風格
**開立：** task_pr.py 2026-12-30 21:06:14（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-041：非互動模式的 `/output-style` 只列出與接受內建風格（REQ-075 FR-075-07）。

行為變更：
- `ommd -p "/output-style"` 只列出內建風格，不再列出自訂風格。
- `ommd -p "/output-style <自訂風格>"` 顯示錯誤、以結束碼 1 結束，不寫設定檔、不送請求。以前會寫入 `.claude/settings.local.json`。
- 互動模式不變。`-p` 要使用自訂風格時，在設定檔寫 `outputStyle`。
- 自訂風格與內建同名時，`-p` 仍可選該名稱；實際套用的是同名的自訂內容（既有行為）。

測試（GitHub Actions，commit `3fd0146a3`，oh-my-moda-cli）：
- `sa095_` 9 項通過（run 52753646711）
- `sa031_` 27 項通過（run 52754042310）
- `sa027_` 4 項通過（run 52754408323）
- `d159_` 2 項通過（run 52754882825）

`docs/usage.md` 已更新。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1047 116538182b12842445022b50a08c7ef62d5de648（pr_merge.py）
