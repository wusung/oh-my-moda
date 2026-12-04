**Task ID:** SA-034
**From:** SA
**To:** swe-N (assign to swe-1)
**Assignee:** swe-1
**Background:** 完成 最大預算預算预算 (“--max-budget-usd”) 功能，已在 `ommd` CLI 中加入對應參數與占位回應。
**Scope:** 在 `crates/oh-my-moda-cli/src/main.rs` 新增 `max_budget_usd` 參數解析與占位處理。
**Acceptance Criteria:**
- 執行 `ommd --max-budget-usd 0.01 --print "test"` 如果預計費用 > 0.01，系絡將後出 "Budget limit of $0.01 USD exceeded." 幾內放失。
- 執行 `ommd --max-budget-usd 1000 --print "test"` 在存在費用不超限情況下，系絡應變為正常輸出。
**Artifact Location:**
- 代碼修改：`oh-my-moda/crates/oh-my-moda-cli/src/main.rs`
- 需求文件：`docs/requirements/sa/REQ-034-max-budget.md`
**Notes:** 待後續實作實驗證費用評值並將話出對應。
