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

**triage 裁決（2026-12-20，2026-12-21 更新）：修正，不 revert。**

- Step 1：`ci-result.sh --sha 904d240601a1 --baseline 904d240601a1^1` → BASE 50640967820 failed=5（d060_max_tokens 5 項，預存在）；CI NEWFAIL 8（sa043_permission_prompts ×7 + sa074_run_loop ×1），run=50641420391 base=50640967820。PR #514 將 5 項 d060 FIXED，但造成 8 項新失敗。
- Step 2：`git show --stat 904d240601a1`：PR #514 (D-060 Redo) 改動 `max_tokens.rs`、`model_limits.rs`（新檔）、`anthropic.rs`、`moda.rs`、`critique.rs` 等，核心改動是 `resolve_max_tokens` 由同步改為 async，在發訊息前先對 `GET /v1/models` 抓模型上限。
- 根因（已確認兩者同根因）：PR #514 (D-060 Redo) 將 `resolve_max_tokens` 由同步改為 async，於發訊息前先對 `GET /v1/models` 抓模型上限。
  - sa043_permission_prompts：自有 `mock()` 未處理 `GET /v1/models`，佔用 mock 連線槽位 #0 並儲存空 body，使 `bodies.get(1)`（原為工具結果，應含 `"denied automatically"`）變成初始訊息 JSON，7 項 sa043 斷言失敗。
  - sa074_run_loop：`start_mock()` 未處理 `GET /v1/models`，mock hits 從 1 變 2，`assert_eq!(hits.load(), 1)` 失敗。
  - 修：兩者 mock 循環皆加入 `GET /v1_models` 偵測，回 404 並 `continue`（不儲存 body、不計入 hits、不消耗 canned response），參照 `common/mod.rs` `start_echo_mock`（第 62-68 行）。
- 派出：從 main 開 worktree `MAIN-CI-fail-904d240601a1-swe-20261220`（後已移除），修 `sa043_permission_prompts.rs` 與 `sa074_run_loop.rs`，commit `09b458dca`，cargo test sa043 11/11 Pass、sa074 2/2 Pass。MERGE-UNKNOWN 裁決後補建 worktree `/home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-904d240601a1-sa043-sa074`（HEAD `09b458dca`），合併單 Worktree 欄已更正。
- PR：#534（branch `MAIN-CI-fail-904d240601a1-sa043-sa074`，commit `09b458dca`），**已合入 main**（merge commit `96c62d76654c20099c854696652ec15d2738e312`，pr_merge.py）。merge-facts 現為 done。合併單 Worktree 欄已更正為 `/home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-904d240601a1-sa043-sa074`。
- 同時請 PM 登錄 defect（Source=defect，優先度最高／擋部署），不等 PM。

**驗收（已驗證 2026-12-21）：** `ci-result.sh --sha 95b36dcb2` → `JOB build-test success`、`CI PASS 50663816639`（run 50663816639, commit 95b36dcb2）。d060 維持 FIXED，sa043 與 sa074_run_loop 全 Pass。（PR #534 已合入，fix 在 main 上；merge commit 96c62d766 是 HEAD 95b36dcb2 的 ancestor。）

**不需修：** PR #534（commit 09b458dca）已合入 main（merge commit 96c62d766），CI build-test 已驗證綠燈（run 50663816639，commit 95b36dcb2），sa043 與 sa074_run_loop 全 Pass，修正在 main 上，無需再派 swe 或開新 PR。

Co-Authored-By: Claude Code <noreply@anthropic.com>
