**Task ID:** D-081
**PR:** #552 https://github.com/wusung/oh-my-moda/pull/552
**分支：** D-081-swe-20262100
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-081-swe-20262100
**Head：** 01ba8900bd3c8834698eaca103cbdf14364f2679
**標題：** D-081: usage/cost/stats 改用 API usage 取代文字長度估算
**開立：** task_pr.py 2026-12-21 06:46:52（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-081: usage/cost/stats 改用 API usage 取代文字長度估算

Task ID: D-081
分支：D-081-swe-20262100
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-081-swe-20262100/oh-my-moda
Head：01ba8900b (git log --oneline main..HEAD 見下方)

改了哪些檔與原因：
- crates/oh-my-moda-agent/src/history.rs：HistoryEntry::Assistant 新增 usage 欄位；record_assistant 寫入 API usage；to_generation 填回 usage。
- crates/oh-my-moda-cli/src/commands/usage.rs：stats_from_history 優先以 API usage 加總，缺則估算並標記 estimated；新增 cost_for_usage pub(crate)；build_usage_section 在總 tokens 標示（估算）。
- crates/oh-my-moda-cli/src/commands/usage/breakdown.rs：attribute_entries 有 API usage 時以 input+output 計入視窗總 tokens。
- crates/oh-my-moda-cli/src/statusline/payload.rs：Snapshot 新增 total_cost_usd/total_api_duration_ms；count_history 改用 API usage；context_window_size 由 snapshot_payload 依模型實際上限設定；build_payload cost 欄位填實。
- crates/oh-my-moda-cli/src/statusline.rs + interactive/goal_command.rs：before_prompt/snapshot_payload 傳入 total_cost_usd，由互動迴圈以 transcript API usage × modelPricing 計算。
- crates/oh-my-moda-cli/src/commands/default.rs：stream-json make_result total_cost_usd 填實。
- 多處測試補 usage: None 以適應新欄位；commands/usage/tests.rs 補 d081_stats_uses_api_usage 與 d081_stats_falls_back_to_estimate_when_missing_usage。

驗收條件：cargo check --workspace --tests 通過；cli lib 94 passed；agent lib 383 passed（3 個 auth 環境測試失敗為 pre-existing，與 D-081 無關）；bin ommd 與 d018/auth_status/plugin::install 失敗皆為 pre-existing 環境/TTY/憑證問題，非 D-081 造成。

git log --oneline main..HEAD:
01ba8900b D-081: usage/cost/stats 改用 API usage 取代文字長度估算

Co-Authored-By: Claude Code <noreply@anthropic.com>
