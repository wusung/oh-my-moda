**Task ID:** SA-029
**From:** SA
**To:** swe-N (assign to swe-1)
**Assignee:** swe-1
**Background:** 完成 Model 選擇 (--model 與 --fallback-model) 功能，已在 `ommd` CLI 中加入 `model` 和 `fallback_model` 參數並在輸出中加上占位訊息。
**Scope:** 在 `crates/oh-my-moda-cli/src/main.rs` 加入 `model` 和 `fallback_model` 參數解析以及占位回應處理。
**Acceptance Criteria:**
- 執行 `ommd --model claude-3-opus-20240229` 時，程式顯示 "Model selected: claude-3-opus-20240229. Placeholder not implemented." 並退出。
- 執行 `ommd --fallback-model "claude-3-sonnet-20240229"` 時，系統顯示 "Fallback model(s): claude-3-sonnet-20240229. Placeholder not implemented." 並退出。
**Artifact Location:**
- 代碼修改：`crates/oh-my-moda-cli/src/main.rs`
- 需求文件：`docs/requirements/sa/REQ-029-model.md`
**Notes:** 需下次安装其他模型對應後再進行正文流評估。