**Task ID:** MAIN-CI-fail-904d240601a1
**From:** 推進器（pr_pump.py worker，自動）
**To:** triage（wD:pF8）
**Background:** task／fix PR #514 合入 main（merge commit 904d240601a1518ab29e0932e8f3d8503bcf537d）後，main push 的 CI 失敗，且相對合併前的基準（904d240601a1518ab29e0932e8f3d8503bcf537d^1）是新失敗：
> CI NEWFAIL 8 sa043_permission_prompts::ac043_02_none_denies_automatically,sa043_permission_prompts::ac043_03_none_with_bypass_permissions_runs,sa043_permission_prompts::ac043_04_default_host_without_handler_denies_needs_approval,sa043_permission_prompts::ac043_05_prompt_tool_allow_runs_call,sa043_pe
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha 904d240601a1518ab29e0932e8f3d8503bcf537d --timeout 0 --baseline 904d240601a1518ab29e0932e8f3d8503bcf537d^1 2>&1 | tail -30`，貼真實輸出。
2. 裁決：修正（派 swe 開新任務或 fix 分支，以 task_pr.py 開 PR）或 revert（revert 也走 PR）；`git -C /home/ubuntu/Workspace/oh-my-moda show --stat 904d240601a1518ab29e0932e8f3d8503bcf537d` 看合入內容。
3. 裁決與派出的單寫在本單 Reply。

## Reply

**triage 裁決（2026-12-20）：修正，不 revert。**

- Step 1：`ci-result.sh --sha 904d240601a1 --baseline 904d240601a1^1` → BASE 50640967820 failed=5（d060_max_tokens 5 項，預存在）；CI NEWFAIL 8（sa043_permission_prompts ×7 + sa074_run_loop ×1），run=50641420391 base=50640967820。PR #514 將 5 項 d060 FIXED，但造成 8 項新失敗。
- Step 2：`git show --stat 904d240601a1`：PR #514 (D-060 Redo) 改動 `max_tokens.rs`、`model_limits.rs`（新檔）、`anthropic.rs`、`moda.rs`、`critique.rs` 等，核心改動是 `resolve_max_tokens` 由同步改為 async，在發訊息前先對 `GET /v1/models` 抓模型上限。
- 根因：sa043_permission_prompts 的自有 `mock()`（`crates/oh-my-moda-cli/tests/sa043_permission_prompts.rs:17`）不處理 `GET /v1/models`。D-060 Redo 讓 `resolve_max_tokens` 先打這個請求，佔用 mock 連線槽位 #0 並儲存空 body，使 `bodies.get(1)`（原為工具結果，應含 `"denied automatically"`）變成初始訊息 JSON，7 項 sa043 斷言失敗。`start_echo_mock`（common/mod.rs）已在 PR #514 裡補了 GET /v1_models 404+continue，但 sa043 的 mock 漏了。sa074_run_loop ×1 待 swe 進一步確認是否同根因（critique.rs 單行改動）。
- 派出：從 main 開 worktree＋swe-N，修 sa043 mock 加入 GET /v1_models 404+continue（參照 common/mod.rs 第 62-68 行），並確認 sa074_run_loop；通過 `cargo test --workspace --no-fail-fast` 後 commit，以 `task_pr.py open` 開 PR。
- 同時請 PM 登錄 defect（Source=defect，優先度最高／擋部署），不等 PM。

**驗收：** CI build-test job 於 main 上綠燈（0 失敗），d060 維持 FIXED，sa043 與 sa074_run_loop 全 Pass。

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
