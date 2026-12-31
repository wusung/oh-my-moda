**Task ID:** D-206
**PR:** #1094 https://github.com/wusung/oh-my-moda/pull/1094
**分支：** D-206-swe-20262769
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-206-swe-20262769
**Head：** b0aafb137a1360267f9807dc54c75e4eb0887bfb
**標題：** 終端標題濾除名稱中的控制字元
**開立：** task_pr.py 2026-12-31 18:36:59（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-206
**分支:** D-206-swe-20262769

## 改動

會話名稱中的控制字元（ESC、BEL、ST、C1 等）不再原樣寫進終端標題，避免名稱結束標題序列後改動畫面。

- 新增 `terminal_title::set`，`--name`、`/clear`、`/resume` 三條路徑都由它輸出標題。
- 新增 `terminal_chars::without_hidden`：控制字元、看不見的字元與換行換成空白，再去除頭尾空白。結果是空字串時不改標題。
- 一般名稱（含中文）的標題不變；會話紀錄存的名稱不改。

## 測試

Commit `b0aafb137`：

- oh-my-moda-cli `d206_`：4 項通過（run 52948124074）
- oh-my-moda-cli `d195_`：10 項通過（run 52948379862）
- oh-my-moda-cli `session_name`：9 項通過（run 52948687133）
- oh-my-moda-config `--lib`：1282 項通過（run 52948982273）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1094 d6ed9b08876de7d5bc92d6f4c74bc187b6f1d648（pr_merge.py）
