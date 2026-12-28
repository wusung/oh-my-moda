**Task ID:** D-109
**PR:** #913 https://github.com/wusung/oh-my-moda/pull/913
**分支：** D-109-swe-20262541
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-109-swe-20262541
**Head：** d21afda6969d49cd85845b53a562fe494bbacfa2
**標題：** D-109: 斷線保留與重送（FR-168-27/28，AC-168-34~40）修正
**開立：** task_pr.py 2026-12-29 04:56:59（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-109（PR 檢查沒過，修正；PR #913 重推）
**分支:** D-109-swe-20262541
**worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-109-swe-20262541
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-109-swe-20262571.md（最後一節：lead 審查）；退回原因 /home/ubuntu/Workspace/oh-my-moda/handoff/D-109-verify-fail.md

**本次修正（CI NEWFAIL run 52378719286，3 個既有測試）：**
- `d214_live_reply::received_text_survives_interrupts_and_errors`：斷線後多一行 `(connection lost; response restarted)`（FR-168-27 重送，AC-168-35）；預期更新。計數改去掉 `END` 的 `●`。
- `d217_interrupted_history::text_from_a_dropped_connection_is_not_kept`：等待條件改為畫面出現 `END`（重送的回覆）；請求 2（重送）與請求 3（`next`）都斷言不含 `Abandoned`、不含中斷說明。
- `d244_tls_message_stop::closing_before_message_stop_is_still_an_error`：拆出 `stop_reason` 段。`CloseBeforeStop`（無 stop_reason、無 message_stop）→ 結束碼 1、請求數 4、輸出含 `Connection lost mid-response.`。新增 `closing_after_stop_reason_completes_the_turn`（AC-168-40）→ 結束碼 0、請求數 1。需求衝突依 lead 裁決以 AC-168-40 為準。
- 產品程式碼本次未改。

**未做（範圍外）:** 無。

**驗收（GitHub，QUICK PASS）:**
- `oh-my-moda-cli d214_` — run 52382654899（8 passed）
- `oh-my-moda-cli d217_` — run 52383003995（13 passed）
- `oh-my-moda-cli d244_` — run 52383372652（5 passed）
- `oh-my-moda-cli d109_` — run 52383693861（10 passed）
- 本機 `quick_test.py check oh-my-moda-cli` 通過；`module_lint.py` → MODULE-LINT OK 1137。

**分支 commit（main..HEAD）:**

**已合入：** PR #913 213ceacbd4d24010a849df096799858f380a016c（pr_merge.py）
