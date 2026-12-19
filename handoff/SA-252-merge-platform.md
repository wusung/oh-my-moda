**Task ID:** SA-252
**PR:** #397 https://github.com/wusung/oh-my-moda/pull/397
**分支：** SA-252-swe-20261845
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-252-swe-20261845
**Head：** ab26b1b3fe03e1d93b0d3b78515c36d30c4d9639
**標題：** SA-252: Code conventions
**開立：** task_pr.py 2026-12-19 21:27:58（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要
SA-252 實作 REQ-242 程式碼慣例偵測模組，讓 ommd 建議程式碼變更時能參考專案既有風格（縮排型別/寬度、函式命名慣例）。

## 變更
- 新增 `oh-my-moda/crates/oh-my-moda-agent/src/code_conventions.rs`：偵測縮排（Spaces(n)/Tabs/Unknown）與函式命名（snake_case/camelCase/PascalCase/Unknown），僅偵測不自動修改檔案（FR-242-02、AC-242-03），偵測不確定時回傳 Unknown 供呼叫端決定是否詢問使用者（FR-242-03，AC-242-01/02）。
- 新增單元測試 `code_conventions/tests.rs`（11 測試皆通過）。
- `lib.rs` 依字母序註冊 `pub mod code_conventions;`（AGENTS.md 模組化規則）。

## 驗證
- `cargo check --workspace --tests`：通過
- `cargo test --workspace --no-fail-fast`：code_conventions 11 測試全通過；其餘單元測試 0 失敗（`commands::plugin::install::tests::install_command_timed_out_sets_command_failed` 為與本次變更無關的預先存在失敗）。

## 對應
- REQ：docs/requirements/sa/REQ-242-code-conventions.md
- Task ID：SA-252（Pending，P2，lead flow line）

Co-Authored-By: Claude Code <noreply@anthropic.com>

**已合入：** PR #397 1d2921385df09554aeda042654d96709959b2ed5（pr_merge.py）
