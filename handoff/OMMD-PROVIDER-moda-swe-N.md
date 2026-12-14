**Task ID:** OMMD-PROVIDER-moda
**From:** triage (wD:pF8)
**To:** swe-N
**Assignee:** swe-N (pane wD:pV for swe-1, or appropriate pane for other swe-N instances)
**Background:** ommd 持續傳遞無效模型名稱「moda」給 API endpoint，導致 HTTP 400 錯誤。根因為 ommd 程式碼未正確區分 provider 與 model，將 provider 名稱當作 model 送出。
**Root Cause:** 
1. crates/oh-my-moda-model/src/moda.rs line 68: 硬編碼 `model: "moda".to_string(),`
2. crates/oh-my-moda-cli/src/main.rs 使用 "moda" 作為預設 model
3. crates/oh-my-moda-config/settings.rs 當未設定 OMMD_MODEL 時預設為 "moda"
**Scope:** 修正 ommd 中的 model 傳遞邏輯，使其：
1. 使用 OMMD_* 環境變數前綴（不使用 ANTHROPIC_*）
2. 正確區分 provider 與 model
3. 從 moda 端點的 /v1/models 獲取模型清單
4. 不再發送 model=moda 請求
**Acceptance Criteria:**
1. 已部署 ommd 在沙盒以現有環境送出一句話能取得回應
2. 請求中不再出現 model=moda
3. /model 可列出並切換 moda 端點的模型
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda (worktree 將由 lead 建立)
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/crates/oh-my-moda-model/src/moda.rs
2. Edit 同檔：移除硬編碼的 model 名稱，改為從設定讀取
3. Read /home/ubuntu/Workspace/oh-my-moda/crates/oh-my-moda-cli/src/main.rs
4. Edit 同檔：修改 model 選擇邏輯，優先使用 OMMD_MODEL/env vars，不硬編碼 "moda"
5. Read /home/ubuntu/Workspace/oh-my-moda/crates/oh-my-moda-config/src/settings.rs
6. Edit 同檔：移除 "moda" 預設值，改為要求必須設定 OMMD_MODEL 或提供明確錯誤訊息
7. Bash：cd /home/ubuntu/Workspace/oh-my-moda/oh-my-moda && cargo check --workspace
8. 若 cargo check 通過，則 git add 自己改的檔案並 commit，訊息以 `OMMD-PROVIDER-moda:` 開頭。
9. 在沙盒測試：以已部署 ommd 送出一句話並驗證請求中不含 model=moda
**Notes:** 
- 依使用者最終裁示（補充 5）：環境變數必須用 OMMD_ 前綴，不可用 ANTHROPIC_*
- 模型清單探索由 SA 參考 opencode 作法決定（補充 6）
- ommd 應直連 moda API，不經 LiteLLM（補充 7）