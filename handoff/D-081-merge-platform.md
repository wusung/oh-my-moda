**Task ID:** D-081
**PR:** #858 https://github.com/wusung/oh-my-moda/pull/858
**分支：** D-081-swe-20262485
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-081-swe-20262485
**Head：** b3888f12b95c80c67d155e43fb2673f9fb4d195c
**標題：** Redo 以 API usage 為準計費、填實 statusLine api duration（X1/X1-dur）
**開立：** task_pr.py 2026-12-26 20:45:06（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-081
分支: D-081-swe-20262485
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-081-swe-20262485
派工單路徑: /home/ubuntu/Workspace/oh-my-moda/handoff/D-081-swe-20262485.md
HEAD: b3888f12b

本次修正與原因：
QA 重驗（2026-12-25 04:26）與 PM 判定（2026-12-25 04:30）判定 D-081 ACCEPTANCE FAIL（實作缺陷），見 docs/acceptance/D-081.md ## PM 判定：
- X1：statusLine payload cost.total_cost_usd（0.0198528）與 ommd usage 花費（$0.0198）不一致，輸入 token 不同（payload 3016、usage 3008、端點實際 3000）。PM：D-279 豁免只涵蓋「輸入 token 估算殘留」，不涵蓋花費欄位；擴充範圍明文要求 payload 與 usage 花費一致，目前仍不一致。
- X1-dur：total_api_duration_ms 恆為 0。擴充範圍明文要求由本項填實，production 未設值，未實作。
X3（時限不一致）與上下文用量（D-243）不計入本次 FAIL，由 SA 裁決。

根因：
1. crates/oh-my-moda-cli/src/commands/usage.rs stats_from_history 與 crates/oh-my-moda-cli/src/statusline/payload.rs count_history 對有 API usage 的助手回覆，仍重疊累加使用者輸入、工具結果估算（違反 FR-081-11「以端點回報為準」），導致 payload 與 usage 的輸入 token / 花費不一致（X1）。
2. Usage / Generation 無 api_duration_ms 欄位，total_api_duration_ms 硬編碼 0（X1-dur）。

修正內容（逐檔）：
- crates/oh-my-moda-cli/src/commands/usage.rs：stats_from_history 改為以端點 usage input_tokens 為準，不重疊使用者／注入／工具結果估算；僅會話結尾未被助手回覆吸收的輸入退回估算並標示 estimated（FR-081-11）。
- crates/oh-my-moda-cli/src/statusline/payload.rs：count_history 採用同一 FR-081-11 邏輯，並累加 total_api_duration_ms。
- crates/oh-my-moda-model/src/traits.rs：Usage 新增 api_duration_ms 欄位；to_api_json 一併寫入 transcript。
- crates/oh-my-moda-agent/src/loop_/interrupted.rs：generate_once 計時並將 api_duration_ms 寫入 generation.usage；endpoint 未回報 usage 時建立僅含 duration 的紀錄。
- crates/oh-my-moda-model/src/anthropic/response.rs：解析 usage.api_duration_ms。
- crates/oh-my-moda-model/src/anthropic/sse.rs：merge_usage 合併 api_duration_ms。
- crates/oh-my-moda-cli/src/commands/usage/tests.rs：補 stats_from_history 以端點 input 為準、中斷請求退估算並標示 estimated 的單元測試。
- crates/oh-my-moda-cli/src/statusline/tests.rs：補 count_history 累加 api_duration_ms 的單元測試。
- docs/notes/swe/D-081.md：檔尾加入 2026-12-26 swe-20262485 Redo 筆記（結果、根因、教訓）。

git log --oneline main..HEAD:
b3888f12b D-081: Redo 以 API usage 為準計費、填實 statusLine api duration（X1/X1-dur）

驗收條件：
- usage／cost／stats（子命令與 -p /usage）以 transcript assistant 行的 API usage 加總（含 cache 讀寫 token 若有），缺 usage 的舊紀錄才退回估算並標示「估算」（FR-081-11，X1 根除）。
- statusLine payload cost.total_cost_usd 與 ommd usage 花費採用同一套 token 數（X1 通過）。
- statusLine payload total_api_duration_ms 填實，不再恆為 0（X1-dur 通過）。
- /cost 與 /stats 與 /usage 輸出相同（AC-081-05 維持）。
- cargo check --workspace --tests 通過；cargo test --workspace --no-fail-fast 通過（auth/TLS/terminal 相關既有紅燈與此任務無關）。
- module_lint MODULE-LINT OK；單一函式 ≤100 行、檔案 ≤800 行均未超標，無需更新 module-baseline.json。
- commit 訊息含 D-081；以 task_pr.py open D-081 開 task PR（不自行合併、不移除 worktree、不 prompt platform；推進器之後開 review tab）。

純文件：否。
大量刪除：否。
