**Task ID:** D-081
**PR:** #578 https://github.com/wusung/oh-my-moda/pull/578
**分支：** D-081-swe-20262145
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-081-swe-20262145
**Head：** ae175ccfda55ac649e9e4f185af8e6767c1ae4b3
**標題：** D-081: usage/cost/stats 改用 API 回傳的 usage 而非本地估算
**開立：** task_pr.py 2026-12-21 22:56:00（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-081
分支: D-081-swe-20262145
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-081-swe-20262145/oh-my-moda
派工單路徑: /home/ubuntu/Workspace/oh-my-moda/handoff/D-081-swe-20262155.md

git log --oneline main..HEAD:
ae175ccfd D-081: 修正 lint，將 default.rs::run 拆分為 print_prompt_text 小函式並下修 module-baseline
aa1b6454d D-081: usage/cost/stats 改用 API 回傳的 usage 而非本地估算

本次修正與原因：
- PR #578 CI lint 不過（run 50803107289，job=lint）：module_lint 檢出 `default.rs::run` 273 行 > module-baseline.json 基準 268 行。D-081 在 `run()` 內加 `--print` result 的 `total_cost_usd`，使已列入基準的超長函式變大，違反「程式碼結構：模組化」棘輪規則（基準內項目不得變大）。
- 修正：把 `run()` 內 `--print` 時的提示詞讀取邏輯拆出為 `print_prompt_text()` 小函式（≤100 行），使 `run` 回到 258 行（低於基準值），並以 `module_lint.py --write-baseline` 下修 baseline（268→258），與程式碼同一個 commit（ae175ccfd）。
- 補寫 docs/notes/swe/D-081.md 2026-12-21 swe-20262155 筆記（退回項目、根因、教訓）。
- 未動其他任務檔；未碰 .github/、scripts/（除 baseline 下修）、未合併 main、未移除 worktree。

驗收條件：
- usage／cost／stats 以 transcript assistant 行的 API usage 加總（含 cache 讀寫 token 若有），缺 usage 的舊紀錄才退回估算並標示「估算」。
- breakdown 同步。
- statusLine stdin 的 context_window（total_input／output_tokens、used_percentage）改用 API usage；context_window_size 依模型實際上限而非固定 128000。
- statusLine payload cost.total_cost_usd、total_api_duration_ms 與 stream-json result 的 total_cost_usd 填實（同一資料來源：transcript 的 API usage＋modelPricing）。
- cargo check --workspace--tests 與 cargo test --workspace --no-fail-fast 通過（非 D-081 相關既有紅燈：auth/terminal echo 與此任務無關，為環境需憑證/tty；本次只動 default.rs 與 baseline，未改 auth）。
- commit 訊息含 D-081；以 task_pr.py open D-081 開 task PR。

本機驗證：cargo check --workspace --tests 無錯誤；cargo test --workspace --no-fail-fast 僅 auth/terminal 相關既有紅燈；module_lint MODULE-LINT OK 507。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
