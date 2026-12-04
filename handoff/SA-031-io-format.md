**Task ID:** SA-031
**From:** SA
**To:** swe-N (assign to swe-1)
**Assignee:** swe-1
**Background:** 完成 I/O 格式選項 (--input-format / --output-format / --json-schema / --prompt-suggestions) 功能，已在 `omd` CLI 中加入對應參數與占位回應。
**Scope:** 在 `crates/oh-my-omda-cli/src/main.rs` 新增 I/O 相關旗標之解析與占位回應。
**Acceptance Criteria:**
- `omd --input-format json --print "test"` 顯示 "Input format set to json. Placeholder not implemented." 並退出。
- `omd --output-format yaml --print "test"` 顯示 "Output format set to yaml. Placeholder not implemented." 並退出。
- `omd --json-schema '{"type":"object"}' --print "test"` 顯示 "JSON schema set to {\"type\":\"object\"}. Placeholder not implemented." 並退出。
- `omd --prompt-suggestions auto --print "test"` 顯示 "Prompt suggestions set to auto. Placeholder not implemented." 並退出。
**Artifact Location:**
- 代碼修改：`oh-my-omda/crates/oh-my-omda-cli/src/main.rs`
- 需求文件：`docs/requirements/sa/REQ-031-io-format.md`
**Notes:** 待後續實作完整 I/O 格式化機制。
