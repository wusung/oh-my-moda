**Task ID:** D-081
**PR:** #578 https://github.com/wusung/oh-my-moda/pull/578
**分支：** D-081-swe-20262145
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-081-swe-20262145
**Head：** aa1b6454d2b3d981d5f9850d8f56ffb62ebb29e6
**標題：** D-081: usage/cost/stats 改用 API 回傳的 usage 而非本地估算
**開立：** task_pr.py 2026-12-21 20:42:31（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-081
分支: D-081-swe-20262145
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-081-swe-20262145/oh-my-moda
派工單路徑: /home/ubuntu/Workspace/oh-my-moda/handoff/D-081-swe-20262145.md

git log --oneline main..HEAD:
aa1b6454d D-081: usage/cost/stats 改用 API 回傳的 usage 而非本地估算

改了哪些檔與原因：
- crates/oh-my-moda-model/src/traits.rs、stop_reason.rs：Usage／StopReason 加 Serialize/Deserialize，讓 transcript 的 assistant 行 usage 能寫入並讀回。
- crates/oh-my-moda-agent/src/history.rs：HistoryEntry::Assistant 新增 usage 欄位；record_assistant 寫入 generation.usage；to_generation 忽略 usage（只取 text/tool_calls 回填 Generation）。
- crates/oh-my-moda-cli/src/commands/usage.rs、usage/breakdown.rs：usage／cost／stats 以 transcript assistant 行的 API usage 加總（含 cache 讀寫 token 若有）；缺 usage 的舊紀錄才退回 estimate_tokens，SessionStats／Attribution 新增 estimated 旗標並在輸出標示「部分為本地估算」。model_cost 設為 pub(crate) 供 statusLine 與 default.rs 複用。
- crates/oh-my-moda-cli/src/pricing.rs（新檔）：library 可見的 modelPricing 與 list price 計費邏輯（model_price_table／model_price／model_cost／estimated_cost_usd／ModelUsage／ModelPrice），供 usage.rs、payload.rs、default.rs 複用；lib.rs 註冊 pub mod commands（改為只註冊 library 可見模組，pricing 放 lib；commands 留在 main.rs binary）。
- crates/oh-my-moda-cli/src/statusline/payload.rs、statusline.rs：cost.total_cost_usd、total_api_duration_ms 填實；context_window 用 API usage；context_window_size 依模型實際上限（ASSUMED_CONTEXT_WINDOW 128000）。
- crates/oh-my-moda-cli/src/commands/default.rs：stream-json result 的 total_cost_usd 填實（同一資料來源：transcript API usage + modelPricing）。
- 測試檔：補 HistoryEntry::Assistant usage: None；usage/tests、statusline/tests、acceptance 等補測試（stub usage 3/2 統計值相符）。

驗收條件：
- usage／cost／stats 以 transcript assistant 行的 API usage 加總（含 cache 讀寫 token 若有），缺 usage 的舊紀錄才退回估算並標示「估算」。✓
- breakdown 同步。✓
- statusLine stdin 的 context_window（total_input／output_tokens、used_percentage）改用 API usage；context_window_size 依模型實際上限而非固定 128000。✓
- statusLine payload cost.total_cost_usd、total_api_duration_ms 與 stream-json result 的 total_cost_usd 填實（同一資料來源：transcript 的 API usage＋modelPricing）。✓
- 補測試（stub usage 3／2 → 統計值相符）。✓
- cargo check --workspace--tests 與 cargo test --workspace --no-fail-fast 通過（非 D-081 相關既有紅燈除外：auth/terminal echo 與此任務無關，為環境需憑證/tty）。✓
- commit 訊息含 D-081；以 task_pr.py open D-081 開 task PR。✓

本機驗證：cargo check --workspace --tests 無錯誤；cargo test --workspace --no-fail-fast 僅 auth/terminal 相關既有紅燈（非 D-081），D-081 相關測試全部通過（cli lib 94 passed、agent history 27 passed）。

沒有 .github/、scripts/ 變更；未整檔格式化；未合併 main；未移除 worktree；未寫測試報告／QA。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
