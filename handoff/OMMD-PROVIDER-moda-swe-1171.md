**Task ID:** OMMD-PROVIDER-moda-swe-1171
**From:** triage（wD:pF8）
**To:** swe-N
**Assignee:** swe-1171
**Background:** ommd 持續傳遞無效模型名稱「moda」給 API endpoint，導致 HTTP 400 錯誤。根源在 crates/oh-my-moda-model/src/moda.rs 第 68 行：ModaModel::new() 硬編碼 model: "moda".to_string()，使得無論 settings 或環境變數設定何種模型，都會傳送 "moda" 作為 model 參數給 API。此為 ommd 實作缺陷，直接阻塞所有 ommd 功能。
**Scope:** 修正 ommd 中 model 傳遞邏輯，使其不再送出 model=moda，並能以正常模型名稱呼叫 API。
**Acceptance Criteria:** 
1. cargo check --workspace 通過
2. 已 commit 所有變更
3. 已寫 handoff/OMMD-PROVIDER-moda-swe-1171-merge-platform.md
4. 請求中不再出現 model=moda
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-model/src/moda.rs
2. Edit 同檔：修改 ModaModel::new() 使其接受 model 參數或從 settings 讀取模型名稱
3. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-cli/src/main.rs
4. Edit 相關檔案：更新 model 名稱傳遞邏輯
5. Bash：cd /home/ubuntu/Workspace/oh-my-moda/oh-my-moda && cargo check --workspace 2>&1 | tail -20，貼真實輸出
6. Edit 同檔：commit 所有變更（訊息含 Task ID）
7. Write /home/ubuntu/Workspace/oh-my-moda/handoff/OMMD-PROVIDER-moda-swe-1171-merge-platform.md（Task ID、分支、worktree、交接單路徑、check 輸出、git log、驗收條件）
**Notes:** 不要載入任何 skill；不送 coordinator。
