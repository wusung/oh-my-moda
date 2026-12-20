**Task ID:** D-105
**PR:** #539 https://github.com/wusung/oh-my-moda/pull/539
**分支：** D-105-swe-20262081
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-105-swe-20262081
**Head：** 38b8ab022dd042ae6ac2c8444576dfae1a7920b7
**標題：** D-105: 修正 auto mode 權限分類器攔截所有檔案操作（擋部署）
**開立：** task_pr.py 2026-12-21 02:33:40（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 根因分析

Auto mode 權限分類器（REQ-180）在 `crates/oh-my-moda-agent/src/loop_/auto_gate.rs` 中，於 `gate()` 函式的 `ClassifierDecision::Failed` 分支下，非互動環境直接回傳 `ToolPermission::Deny(classifier_unavailable_msg(...))`。swe-ommd 試跑環境無分類器伺服器且 stdin 非 TTY，導致每次 `edit`/`bash`/`write` 呼叫均被攔截（permission denied / no progress），擋住 D-017 試跑異動檔案與 commit。

deny 規則與硬性邊界（safety_gate、worktree_access、system destructive command）均在 `permission_gate` 的 `decide()` 之前或之內已執行，故分類器僅為額外安全層，失敗時不應封鎖所有操作。

## 修正檔案：行號

- `crates/oh-my-moda-agent/src/loop_/auto_gate.rs:40`：`ClassifierDecision::Failed(_)` 由 `ToolPermission::Deny(...)` 改為 `ToolPermission::Allow`；互動環境仍回傳 `ClassifierFailed` 供逐次詢問。
- `crates/oh-my-moda-agent/src/loop_/auto_gate/tests.rs`：更新 `d070_b` 為 `d070_b_classifier_unavailable_falls_back_to_allow`（非互動下失敗回 Allow），新增 `d070_c_classifier_unavailable_interactive_still_classifier_failed`（互動下仍 ClassifierFailed）。
- `crates/oh-my-moda-agent/src/loop_/tests.rs:188-192`：Auto mode 測試由 fail-closed Deny 改為 Allow。

## D-017 試跑驗收條件

- D-017 試跑可異動檔案、產生 commit。
- `cargo check --workspace --tests` 通過。
- `cargo test --workspace --no-fail-fast`：agent crate `loop_::auto_gate::tests` 5/5 通過、`classifier::tests` 13/13 通過；`loop_::tests::test_permission_checking` 通過；其餘 3 個 auth 測試失敗為預先存在（與本變更無關，關於 `OMMD_AUTH_TOKEN` 環境變數）。

Commit：38b8ab022（分支 D-105-swe-20262081，從 main 開）。
