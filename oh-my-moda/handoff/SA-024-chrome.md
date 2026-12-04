**Task ID:** SA-024
**From:** SA
**To:** swe-N (assign to swe-1)
**Assignee:** swe-1
**Background:** 完成 Chrome 模式 (--chrome) 的需求實作，已在 `ommd` CLI 中加入 `--chrome` 旗標，當啟用時會輸出占位訊息，未來可擴充為啟動 Chrome UI。已更新 REQ-024-chrome.md 並在 README 中對應。
**Scope:** 在 `crates/oh-my-moda-cli/src/main.rs` 添加 `chrome` 參數並在程式入口處檢測此旗標，輸出提示訊息並提前返回。
**Acceptance Criteria:**
- 執行 `ommd --chrome` 時，程式顯示 "Chrome mode requested (--chrome). Launching Chrome UI not yet implemented." 並退出。
- 相關 REQ 檔案已建立且 README 中列有 REQ-024。
**Artifact Location:**
- 代碼變更：`crates/oh-my-moda-cli/src/main.rs`
- 需求文件：`docs/requirements/sa/REQ-024-chrome.md`
**Notes:** 待後續實作真正的 Chrome UI 整合。