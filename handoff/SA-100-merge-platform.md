**Task ID:** SA-100
**PR:** #385 https://github.com/wusung/oh-my-moda/pull/385
**分支：** SA-100-swe-20261817
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-100-swe-20261817
**Head：** 291e06bd91813cd5be89469f028381eb3442c5b2
**標題：** SA-100: 重構 usage.rs 為純函式回傳 String，支援斜線命令複用（REQ-081）
**開立：** task_pr.py 2026-12-19 16:06:22（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-100-swe-20261817
Branch: SA-100-swe-20261817
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-100-swe-20261817/oh-my-moda
Handoff: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-100-swe-20261817.md

改了哪些檔與原因：
crates/oh-my-moda-cli/src/commands/usage.rs — 將 Session 區塊與 Prompt cache 行的輸出邏輯從直接 `println!` 重構為純函式回傳 String（`build_usage_section` / `build_usage_output`），並新增 `run_with_session(session_id, args) -> String` 供斜線命令／測試直接呼叫；`run()` 保持不變（讀取 OMMD_SESSION_ID 環境變數並列印）。此為行為保留的重構，不改變 CLI 輸出。

驗收條件：cargo check --workspace --tests 通過；cargo test --workspace --no-fail-fast 通過，commands::usage::tests 12/12 全通過（含 AC-081-02 對應的 5 折定價、managed_pricing_factor_defaults_to_one、非互動 usage-credits 無網路請求）。

未做原因：REQ-081 列明的 Open Question（modelPricing 組織費率、usage 端點 429 last-known、plan breakdown 歸因資料來源、/clear 後 Session 歸零）由 PM／Lead 裁決，未自行實作；互動式 /usage 斜線命令因 oh-my-moda-agent 不得依賴 oh-my-moda-cli（會形成循環依賴），未在本 PR 加入，留待後續排程。
