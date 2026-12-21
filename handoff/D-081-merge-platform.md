**Task ID:** D-081
**PR:** #578 https://github.com/wusung/oh-my-moda/pull/578
**分支：** D-081-swe-20262145
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-081-swe-20262145
**Head：** b4929034bc970f0d3a3b4efd300bff866c734701
**標題：** D-081: usage/cost/stats 改用 API 回傳的 usage 而非本地估算
**開立：** task_pr.py 2026-12-22 03:40:00（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-081
分支: D-081-swe-20262145
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-081-swe-20262145/oh-my-moda
派工單路徑: /home/ubuntu/Workspace/oh-my-moda/handoff/D-081-swe-20262159.md

本次修正與原因：
PR #578 CI lint 與 review agent 皆未過，已退回。本輪修正 review agent 指出的問題：
statusLine context_window_size 仍維持固定 128000（ASSUMED_CONTEXT_WINDOW，statusline.rs:62 未動），未達 AC「context_window_size 依模型實際上限而非固定 128000」。

修正內容：
- statusline.rs snapshot_payload：context_window_size 改用 model_limits 快取值（ModelLimits.context_window）；快取未有該模型時退回 ASSUMED_CONTEXT_WINDOW（128000，不改其定義值）。
- model_limits 新增同步 cached_limits(endpoint, model)：只讀已快取資料，不發任何網路請求，保持 snapshot_payload 同步路徑非阻塞（不在此處同步 GET /v1/models）。
- Model trait 新增 endpoint() 預設方法，AnthropicModel/ModaModel 實作，供 snapshot_payload 取得端點作為快取查鍵。
- 補 stub 測試：model_limits cached_limits 未快取退回 default；statusline snapshot_payload 無快取/無 endpoint 時退回 ASSUMED_CONTEXT_WINDOW。
- 連同 D-081 主要範圍（usage/cost/stats 以 transcript API usage 加總，statusLine cost.total_cost_usd / total_api_duration_ms、stream-json total_cost_usd 填實）已在先前提交完成，本輪不重複實作。

git log --oneline main..HEAD:
b4929034b D-081: statusLine context_window_size 改用 model_limits 快取，不在同步路徑發阻塞 HTTP
ae175ccfd D-081: 修正 lint，將 default.rs::run 拆分為 print_prompt_text 小函式並下修 module-baseline
aa1b6454d D-081: usage/cost/stats 改用 API 回傳的 usage 而非本地估算

驗收條件：
- statusLine payload context_window.context_window_size 改用 model_limits 快取值，無快取時退回 ASSUMED_CONTEXT_WINDOW；不在 snapshot_payload 同步路徑發阻塞 HTTP。
- usage／cost／stats 以 transcript API usage 加總（含 cache 讀寫 token 若有），缺 usage 的舊紀錄才退回估算並標示「估算」。
- breakdown 同步。
- statusLine payload cost.total_cost_usd、total_api_duration_ms 與 stream-json result 的 total_cost_usd 填實。
- cargo check --workspace--tests 與 cargo test --workspace --no-fail-fast 通過（auth/terminal 相關既有紅燈與此任務無關）。
- module_lint MODULE-LINT OK。
- commit 訊息含 D-081；以 task_pr.py open D-081 開 task PR（同一張 PR 更新，重新 review）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #578 f118be72f2f1ae184d0db37855e416cd2129b91c（pr_merge.py）
