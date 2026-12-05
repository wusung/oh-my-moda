**Task ID:** SA-025
**From:** SA
**To:** swe-N (assign to swe-1)
**Assignee:** swe-1
**Background:** 完成 Cloud 功能 (--cloud) 的需求實作，已在 `ommd` CLI 中加入 `--cloud` 參數並提供占位訊息，未來將擴充為真正的 Cloud 會話建立/附加功能。已更新 REQ-025-cloud.md 並在 README 中對應。
**Scope:** 在 `crates/oh-my-moda-cli/src/main.rs` 新增 `cloud` 參數並在程式入口處處理，輸出提示訊息後退出。
**Acceptance Criteria:**
- 執行 `ommd --cloud "test session"` 時，程式顯示 "Cloud mode requested (--cloud test session): Placeholder not implemented." 並退出。
- 相關 REQ 文件已建立且 README 中列有 REQ-025。
**Artifact Location:**
- 代碼變更位置：`crates/oh-my-moda-cli/src/main.rs`
- 需求文件：`docs/requirements/sa/REQ-025-cloud.md`
**Notes:** 後續將實作完整的 Cloud UI 整合與會話管理。