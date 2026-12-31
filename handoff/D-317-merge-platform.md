**Task ID:** D-317
**PR:** #978 https://github.com/wusung/oh-my-moda/pull/978
**分支：** D-317-swe-20262619
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-317-swe-20262619
**Head：** a32e156bb4aabd104557e551b1f8a161b71152aa
**標題：** 停止 Bash 命令時一併結束 timeout 與 setsid 啟動的行程
**開立：** task_pr.py 2026-12-29 21:45:50（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-317：中斷 Bash 後，以 `timeout`/`setsid` 啟動的行程沒有結束。

## 根因
ommd 停止 Bash 命令時只用 `killpg` 停止命令所在的行程群組。GNU `timeout` 自建行程群組，`setsid` 啟動的行程同樣自成群組，兩者都收不到 `killpg` 訊號，外層 `bash` 結束後變成孤兒繼續執行。

## 做法
- 新增 `tool/bash/proc_tree.rs`（Linux `/proc`，不執行 `ps`）：`parse_stat`（程式名稱含空白與括號，從最後一個 `)` 之後切欄位）、`descendants`（跨群組子孫）、`alive(&Proc)`（核對啟動時間，避免 pid 被重複使用時誤殺）、`signal_tree`。
- `proc_group.rs`：`stop_group`、`stop_groups`、`terminate_tree` 先取快照，再對群組與子孫送 SIGTERM → 共用 GRACE 等待 → SIGKILL；三處邏輯抽成共用函式；`kill_tree_now` 直接送 SIGKILL。
- `tasks.rs`：沒有 runtime 時呼叫 `proc_group::kill_tree_now`（`pub(super)`）。
- `output_limit/cleanup.rs`：`stop_all_registered` 先取快照，再停止群組與子孫。
- 不改 `signal_stop_all`（訊號處理函式限制，已知限制，記在筆記）。

## 測試
- 單元測試 7 項（proc_tree、proc_group，含 descendants 6 項）：`proc_` 16 項通過（run 52526622357），`bash` 117 項通過（run 52527153742）。
- 整合測試 8、9（`crates/oh-my-moda-cli/tests/it/d317_timeout_orphan.rs`）：`d317_` 2 項通過（run 52531635830），`d217_` 13 項通過（run 52532117908）。
- `MODULE-LINT OK 1293`；`git status --short` 空。

## 文件
- `docs/usage.md`：補停止子行程說明（v0.12.0 起，Linux 生效，刻意脫離不受影響）。
- `docs/notes/swe/D-317.md`：根因、做法、教訓、已知限制。

沿用 `d217_support` 的 PTY 與模型 stub，隔離 `HOME` 與假憑證，不讀取真實設定。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #978 77cadd5b468c5d493c4615242cb7455b10c48393（pr_merge.py）
