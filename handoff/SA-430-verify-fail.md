**Task ID:** SA-430

## 重驗：PR #1249 lead 審查不通過（head 34d094fc9fc23000e48e18961e06d42ca17ca9af）

**分支／worktree：** `SA-430-swe-20263128` ／ `/home/ubuntu/Workspace/oh-my-moda-wt/SA-430-swe-20263128`

1. FR-409-05 完全沒有實作：啟用 scrub 時，Linux／WSL2 的 `Bash` 要在獨立 PID namespace 執行（沿用 REQ-073 沙盒機制）；建不起來時命令失敗並說明原因，不得靜默退回。AC-409-05 用 `test -d /proc/<ommd pid>` 判定，含不設旗標的對照。
2. 整合測試只有 3 項：AC-409-01～05 逐項走實際行程（`ommd -p` ＋本機 stub，Bash、hook、stdio MCP 三種子行程），每列有只差一個條件的對照。直接呼叫 `sensitive_command` 不算。
3. FR-409-01 的 `!`、背景 `Bash`、statusline、`headersHelper` 與 FR-409-02 的 `OMMD_*` 別名各有斷言。
4. 用 `quick_test.py` 驗證，**本機不跑任何 cargo**（前一輪跑了 `cargo test`）。
5. PR 的 `windows-build` 必須是 success。Reply 逐條列 AC 結果，沒做的寫「未做」。

修好後 commit、`task_pr.py open SA-430` 重推。

**分類：** 實作缺陷
