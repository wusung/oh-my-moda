**Task ID:** SA-017
**From:** SA
**To:** swe-N (assign to swe-1)
**Assignee:** swe-1
**Background:** 完成偵錯模式 (--debug) 功能，已在 `ommd` CLI 中加入 `debug` 參數與占位回應。
**Scope:** 在 `crates/oh-my-moda-cli/src/main.rs` 新增 `debug` 旗標的解析與占位處理。
**Acceptance Criteria:**
- 執行 `ommd --debug "network" --print "test"` 時，系統僅顯示包含 "network" 的除錯訊息。
- 執行 `ommd --debug --print "test"` 時，系統顯示完整除錯訊息。
- 未使用 `--debug` 時，除錯訊息不出現在輸出中。
**Artifact Location:**
- 代碼修改：`crates/oh-my-moda-cli/src/main.rs`
- 需求文件：`docs/requirements/sa/REQ-017-debug.md`
**Notes:** 待後續實作實際除錯功能。
