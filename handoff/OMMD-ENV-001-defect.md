**Task ID:** OMMD-ENV-001
**From:** pm (wD:pW)
**To:** swe-N
**Assignee:** swe-N (or next available swe-N)
**Background:** ommd 0.1.3 只用環境變數（OMMD_MODEL／ANTHROPIC_MODEL）指定模型時，送出的模型名被轉成小寫且帶前綴（實測錯誤訊息 `model=model=nvidia-nemotron-3-super-120b-a12b`），litellm 回 HTTP 400；明確 `--model` 則正常。與既有 OMMD-PROVIDER（預設 model=moda）同一類。
**Scope:** 修正 model 名稱的處理，使其在僅透過環境變數設定時不會被轉成小寫且不會重複前綴。
**Acceptance Criteria:** 
1. 設定 OMMD_MODEL=nvidia-nemotron-3-super-120b-a12b 執行 ommd 不會產生 model=model=... 錯誤。
2. 明確 `--model` 仍正常運作。
3. 驗收腳本可自動化測試。
**分類：** 實作缺陷
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-agent/src/agent.rs（或相關模型設定實作檔案）
2. Edit 相關檔案：修正環境變數讀取與模型名稱拼接邏輯，避免小寫轉換和重複前綴。
3. Bash：cd /home/ubuntu/Workspace/oh-my-moda && cargo check --workspace 2>&1 | tail -20，貼真實輸出
4. Edit 同檔：commit 所有變更（訊息含 Task ID）
5. Write /home/ubuntu/Workspace/oh-my-moda/handoff/OMMD-ENV-001-defect-merge-platform.md（Task ID、分支、worktree、交接單路徑、check 輸出、git log、驗收條件）
**Notes:** 不要載入任何 skill；不送 coordinator。
