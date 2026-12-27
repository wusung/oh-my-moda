**Task ID:** D-081
**PR:** #858 https://github.com/wusung/oh-my-moda/pull/858
**分支：** D-081-swe-20262485
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-081-swe-20262485
**Head：** 8d6ed0bb6b870c819877c590d566a80d7b3661f4
**標題：** Redo 以 API usage 為準計費、填實 statusLine api duration（X1/X1-dur）
**開立：** task_pr.py 2026-12-26 21:52:31（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-081
分支: D-081-swe-20262485
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-081-swe-20262485
派工單路徑: /home/ubuntu/Workspace/oh-my-moda/handoff/D-081-swe-20262488.md
HEAD: 8d6ed0bb6

本次修正與原因：
QA 重驗（2026-12-25）CI FAIL 51949593472（PR #858，head b3888f12b），失敗項為 d243_statusline_context 的 6 個測試（c1_last_tool_round_trip_json/streaming、c1_two_rounds_json/streaming、c4_resume_transcript_without_cache_fields、c5_cost_stays_cumulative）。

根因：b3888f12b 讓 `Usage::to_api_json()` 輸出非決定性的 `api_duration_ms`（每次實測不同，如 9/10/11/13/17/22 ms），導致 d243 對 `context_window.current_usage`（payload.rs line 168）與 transcript usage 的 exact-match 失敗；c5 費用期待值因 FR-081-11 清掉 pending 估算（輸入 1005→1000）需同步調整。count_history 與 payload 費用邏輯本身正確（X1 與 X1-dur 的核心缺陷已在 b3888f12b 修正）。

修正內容（逐檔）：
- crates/oh-my-moda-cli/src/statusline/payload.rs：current_usage 僅輸出 token 欄位（input/cache_creation/cache_read/output），不輸出非決定性的 api_duration_ms；`cost.total_api_duration_ms` 已獨立填實（X1-dur 維持）。
- crates/oh-my-moda-cli/tests/d243_statusline_context.rs：c5 費用期待值 1005→1000（FR-081-11：以端點輸入為準，不重疊使用者訊息估算）；transcript usage 改分欄位斷言並僅檢查 api_duration_ms 為 u64（transcript 保留該欄位，D-081 目標）。
- docs/notes/swe/D-081.md：檔尾加 `## 2026-12-26 swe-20262488` 筆記（結果、根因、教訓）。

git log --oneline main..HEAD:
8d6ed0bb6 D-081: 修正 statusLine current_usage 不輸出非決定性 api_duration_ms，d243 費用期待值依 FR-081-11 調整
b3888f12b D-081: Redo 以 API usage 為準計費、填實 statusLine api duration（X1/X1-dur）

驗收條件：
- usage／cost／stats（子命令與 -p /usage）以 transcript assistant 行的 API usage 加總（含 cache 讀寫 token 若有），缺 usage 的舊紀錄才退回估算並標示「估算」（FR-081-11，X1 根除）。
- statusLine payload cost.total_cost_usd 與 ommd usage 花費採用同一套 token 數（X1 通過）。
- statusLine payload total_api_duration_ms 填實，不再恆為 0（X1-dur 通過）。
- /cost 與 /stats 與 /usage 輸出相同（AC-081-05 維持）。
- cargo check --workspace --tests 通過；cargo test --workspace --no-fail-fast 通過（auth/TLS/terminal 相關既有紅燈與此任務無關；d243 13/13 全過）。
- module_lint MODULE-LINT OK；單一函式 ≤100 行、檔案 ≤800 行均未超標，無需更新 module-baseline.json。
- commit 訊息含 D-081；以 task_pr.py open D-081 開 task PR（不自行合併、不移除 worktree、不 prompt platform；推進器之後開 review tab）。

純文件：否。
大量刪除：否。

**已合入：** PR #858 24455b9017860dc2b8bc302602a96289f0c8ff07（pr_merge.py）
