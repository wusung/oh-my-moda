**Task ID:** MAIN-CI-fail-49551a9ebf13
**From:** 推進器（main_broken.py fix-dispatch，自動）
**To:** triage（wD:pF8）
**Background:** main 最新已完成的 push run（run 50648679932，commit 49551a9ebf13424ea8d1ec3f86849335e60c2e97）CI 失敗，且沒有未修的 MAIN-CI-fail 單涵蓋（不是 task PR 合入造成，例：主 tree 直接 commit 的驗收腳本／文件）。失敗的 job／測試（ci-result.sh）：
> JOB build-test failure
> FAILED sa043_permission_prompts::ac043_02_none_denies_automatically
> FAILED sa043_permission_prompts::ac043_03_none_with_bypass_permissions_runs
> FAILED sa043_permission_prompts::ac043_04_default_host_without_handler_denies_needs_approval
> FAILED sa043_permission_prompts::ac043_05_prompt_tool_allow_runs_call
> FAILED sa043_permission_prompts::ac043_05_prompt_tool_deny_message_is_tool_result
> FAILED sa043_permission_prompts::ac043_06_none_never_asks_prompt_tool
> FAILED sa043_permission_prompts::ac043_08_legacy_deny_behaves_like_none
> FAILED sa074_run_loop::ac016_01_run_with_print_sends_initial_prompt_then_exit_rc0
> CI FAIL 50648679932 tests=8 sa043_permission_prompts::ac043_02_none_denies_automatically,sa043_permission_prompts::ac043_03_none_with_bypass_permissions_runs,sa043_permission_prompts::ac043_04_default
上次綠的 main push run 之後的 commit（上次綠 b439f7dc05ef）：
- 49551a9eb Wusung Peng：Merge pull request #528 from wusung/SA-110-swe-20262048
- d842360f7 wusung：Merge branch 'main' into SA-110-swe-20262048
- 255a59f7c wusung：SA-110: Redo goal 寫入 session transcript 並於 resume 還原、goal 迴圈中輸入不遺失
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha 49551a9ebf13424ea8d1ec3f86849335e60c2e97 --timeout 0 --require scripts-e2e,lint 2>&1 | tail -30`，貼真實輸出。
2. `git -C /home/ubuntu/Workspace/oh-my-moda log --format='%h %an %s' b439f7dc05ef..49551a9ebf13` 找出肇事 commit 與角色。
3. 裁決：修正（寫 handoff/MAIN-CI-fail-49551a9ebf13-verify-fail.md，推進器規則 10 以 swe-fix-start.sh 從 origin/main 開 swe；或交肇事角色在原處修正）或 revert（revert 也走 PR）。
4. 裁決與派出的單寫在本單 Reply。

## Reply

**根因判定：**

main 最新 push run 50648679932（commit 49551a9eb，PR #528 SA-110 merge）CI 失敗，失敗 8 測試：sa043_permission_prompts ×7、sa074_run_loop ×1。此為與 MAIN-CI-fail-904d240601a1 相同的根因：

- D-060 Redo（PR #514）將 `resolve_max_tokens` 改為 async，於發訊息前先打 GET /v1/models 取模型上限（參照 `common/mod.rs::start_echo_mock` 已處理）
- `sa043_permission_prompts.rs::mock()` 與 `sa074_run_loop.rs::start_mock()` 未處理 GET /v1_models 請求，導致連線槽位位移：
  - sa043：`bodies.get(1)` 讀到初始訊息 JSON 而非工具結果，7 項斷言失敗
  - sa074：mock hits 從 1 變 2，`assert_eq!(hits.load(), 1)` 失敗
- PR #534（commit 09b458dca）已開發修正（兩 mock 循環加入 `if buf.starts_with(b"GET ")` 回 404 並 `continue`），**但從未合入 main**（`merge-base --is-ancestor 09b458dca 49551a9eb` 為否；`b439f7dc05ef` 亦不含此修）

肇事 commit：PR #514 D-060 Redo（GET /v1/models 引入），PR #528 SA-110 僅是觸發 CI 重跑的最新 merge，非根因。

**裁決：修正。** 採用 PR #534 已驗證的修正，直接在 `sa043_permission_prompts.rs` 與 `sa074_run_loop.rs` 加入 GET /v1_models 偵測，回 404 並 continue。revert D-060 不合適（D-060 是已上線功能，revert 會破壞 release/v0.9.0 與 v0.8.0 backport）。

**後續動作（全部完成）：**

1. 寫 `handoff/MAIN-CI-fail-49551a9ebf13-verify-fail.md`（分類：實作缺陷）— 已完成。
2. 派 swe-20262068 從 origin/main 開 worktree（/home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-49551a9ebf13-swe-20262068），修正兩檔 mock（sa043_permission_prompts.rs、sa074_run_loop.rs 加入 GET /v1_models 預檢，回 404 並 continue），commit d7666c923（併入 main 解決 PR #537 衝突），以 `task_pr.py open MAIN-CI-fail-49551a9ebf13` 開 PR — 已完成，PR #537 狀態 OPEN。
3. 驗證：`cargo test --test sa043_permission_prompts` 11 passed、`cargo test --test sa074_run_loop` 2 passed、`cargo check --workspace --tests` 通過 — 已完成（auth_status 與 oh-my-moda-agent --lib 失敗與本任務無關，歸其他任務／CI 環境處理）。

**交接單路徑：** `/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-49551a9ebf13-triage.md`（本單）

**PR 紀錄：** `/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-49551a9ebf13-merge-platform.md`（PR #537，head d7666c923）

本單結案，靜候 merge-guard／CI／review 通過後由 pr-merge.sh 合併；不自行 gh merge、不移除 worktree。
