**Task ID:** SA-028
**From:** SA
**To:** swe-N (assign to swe-1)
**Assignee:** swe-1
**Background:** 完成 Effort 功能 (--effort) 的需求實作，已在 `ommd` CLI 中加入 `--effort` 旗標並提供占位訊息。
**Scope:** 在 `crates/oh-my-moda-cli/src/main.rs` 新增 `effort` 參數的解析與占位回應。
**Acceptance Criteria:**
- 執行 `ommd --effort low` 時，程式輸出 "Effort level set to low. Placeholder not implemented." 並退出。
- 相關 REQ 檔案已建立且在 README 中列出。
**Artifact Location:**
- 程式碼修改位置：`crates/oh-my-moda-cli/src/main.rs`
- 需求文件：`docs/requirements/sa/REQ-028-effort.md`
**Notes:** 後續將根據實際需求實作完整 Effort 調整機制。