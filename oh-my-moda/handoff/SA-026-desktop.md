**Task ID:** SA-026
**From:** SA
**To:** swe-N (assign to swe-1)
**Assignee:** swe-1
**Background:** 完成 Desktop 功能 (--desktop) 的需求實作，已在 `ommd` CLI 中加入 `--desktop` 參數並在程式入口處處理占位訊息，不將般運對版需求提供 UI (指代其尚為 placeholder)。
**Scope:** 在 `crates/oh-my-moda-cli/src/main.rs` 新增 `desktop` 參數属性，在程式入口處添加 placeholder 處理以即時輸出訊息并退出。
**Acceptance Criteria:**
- 執行 `ommd --desktop` 時，程式顯示 "Desktop mode requested (--desktop). Launching Desktop UI not yet implemented." 並退出。
- 相關 REQ-026-desktop.md 已建立且 README 中有對應。
**Artifact Location:**
- 代碼修改位置：`crates/oh-my-moda-cli/src/main.rs`
- 需求文件：`docs/requirements/sa/REQ-026-desktop.md`
**Notes:** 對新增的 desktop UI 將在後版發展中實作。