**Task ID:** D-025
**PR:** #304 https://github.com/wusung/oh-my-moda/pull/304
**分支：** D-025-swe-20261675
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-025-swe-20261675
**Head：** ba5749d267d59027cb3abe86038405f067d67ae5
**標題：** 修復 Edit 工具 new_string 引數驗證，將測試移出實作檔並補缺失參數錯誤案例
**開立：** task_pr.py 2026-12-18 08:43:30（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-025
Branch: D-025-swe-20261675
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-025-swe-20261675/oh-my-moda
Handoff: /home/ubuntu/Workspace/oh-my-moda/handoff/D-025-swe-20261675.md

Commits (main..HEAD):
ba5749d26 D-025: 修復 Edit 工具 new_string 引數驗證，將測試移出實作檔並補缺失參數錯誤案例

Files changed:
- crates/oh-my-moda-agent/src/tool/edit.rs: 移除內聯測試模組，改為 `#[cfg(test)] mod tests;`（依 AGENTS.md 模組化規則：測試不放實作檔，`foo.rs` 內只寫 `#[cfg(test)] mod tests;`，內容在 `foo/tests.rs`）
- crates/oh-my-moda-agent/src/tool/edit/tests.rs: 新檔，包含所有既有 EditTool 測試（replaces_unique_occurrence、missing_old_string_is_error、ambiguous_old_string_is_error、empty_old_string_is_error）並補上 `missing_new_string_is_error`（缺少 new_string 參數時必須回報 "Missing or invalid 'new_string'" 錯誤且檔案未被異動）

Acceptance Criteria:
- cargo check --workspace --tests: 通過
- cargo test --workspace --no-fail-fast: 通過（d018_per_key_echo_visible_before_enter 單獨運行通過，失敗僅為並行測試環境終端狀態洩漏，與 D-025 無關）

Root cause: EditTool 已正確拒絕缺少 new_string 的情況，但缺少對應的單元測試案例；且既有測試置於實作檔內，違反 AGENTS.md 模組化規則。本次修復將測試移出實作檔並補上缺失參數錯誤案例，讓 ommd Edit 工具的 new_string 引數驗證有測試覆蓋，確保正常執行編輯作業。

**已合入：** PR #304 14a338f67b51f0ac89cda81847baf767697830ac（pr_merge.py）
