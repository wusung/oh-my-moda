**Task ID:** D-105
**PR:** #539 https://github.com/wusung/oh-my-moda/pull/539
**分支：** D-105-swe-20262081
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-105-swe-20262081
**Head：** 6b83cc055d65f161b25fc63ef0be2c3fd7769a39
**標題：** D-105: 修正 auto mode 權限分類器攔截所有檔案操作（擋部署）
**開立：** task_pr.py 2026-12-21 03:14:53（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 根因分析

Auto mode 權限分類器（REQ-180）在 `crates/oh-my-moda-agent/src/loop_/auto_gate.rs` 中，於 `gate()` 函式的 `ClassifierDecision::Failed` 分支下，非互動環境直接回傳 `ToolPermission::Allow`（D-105 原始做法）。這導致 `sa133_unchecked_action`（SA-133 / REQ-124）的兩個測試失敗：auto mode 分類器不可用時，`--print` 執行不應放行工具，而應拒絕並以 `auto mode could not verify action` 結束（exit 1）。

`loop_.rs:599` 明確註記「分類器失敗不可自動核准，不得放寬為放行」，與 `classifier_failed_denied` 的 fail-closed 行為（FR-180-05）一致：非互動時拒絕，互動時強制詢問使用者。

## 修正檔案

- `crates/oh-my-moda-agent/src/loop_/auto_gate.rs:41`：`ClassifierDecision::Failed(msg)` 由 `ToolPermission::Allow` 改為 `ToolPermission::ClassifierFailed(msg)`，由 `classifier_failed_denied` 處理——非互動時拒絕並 `record`（供 `take_failure()` → exit 1），互動時強制詢問使用者。deny 規則與硬性邊界仍在 `decide()` 之前先行拒絕，不受影響。
- `crates/oh-my-moda-agent/src/loop_/auto_gate/tests.rs`：`d070_b_classifier_unavailable_falls_back_to_allow` 改為 `d070_b_classifier_unavailable_returns_classifier_failed`（非互動下失敗回 `ClassifierFailed`，而非 `Allow`）。
- `crates/oh-my-moda-agent/src/loop_/tests.rs`：`loop_with_mode` 加 `settings.model.endpoint = "http://127.0.0.1:9"` 確保 Auto mode 下分類器不可用（不受 `ANTHROPIC_*` 環境變數影響）；Auto mode 測試由 `gate_is_allow` 改為 `ClassifierFailed`。

## 驗收條件

- `cargo check --workspace --tests`：通過。
- `cargo test --workspace --no-fail-fast`（乾淨 env，模擬 CI）：
  - `loop_::auto_gate::tests`（d070）：5/5 通過
  - `loop_::tests::test_permission_checking`：通過
  - `sa133_unchecked_action`：7/7 通過（之前 CI 失敗的兩個現已通過）
  - 僅剩預先存在且與本任務無關的 `sa043_permission_prompts`（7 個）與 `--bin ommd` `plugin::install`（1 個），基底上同樣失敗，與 D-105 修正無關。

Commit：6b83cc055（分支 D-105-swe-20262081，從 main 開）。
