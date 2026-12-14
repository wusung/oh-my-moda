**Task ID:** V013-followup-swe-execute
**From:** lead（via V013-followup-lead決策）
**To:** swe
**Background:** Lead 決策自 V013-followup-lead：需要執行以下決策：恢復/作廢 verify-fail、關閉 swe tab、處理缺陷、更新驗收／回歸環境。
**Scope:** 
1. 暫停中的 verify-fail：
   - 恢復：SA-011、SA-062、SA-204（刪除 handoff 檔案中的「**暫停：**」行）
   - 作廢：SA-200、SA-203（移至 handoff/archive/ 並刪除對應分支）
2. 已停止的 swe tab：
   - 關閉 swe-1131、swe-1134、swe-1135、swe-1136
   - 刪除分支 DEVELOP-REGRESS-37237a7-swe-1134
3. 已知缺陷：OMMD-PROVIDER (未指定 --model 時預設送 model=moda → HTTP 400)
   - 請 PM 登錄缺陷並派工（缺陷編號：OMMD-PROVIDER-001）
4. 驗收／回歸環境：
   - D-023 腳本修改：不讀取或傳遞 ~/.config/litellm-moda/master_key，改為提示用戶執行指令以設定 key 或使用 ommd 管理的憑證檔。
   - 更新回歸腳本以符合此決議。


**Steps:**
1. 暫停中的 verify-fail：
   - 前往 handoff/ 目錄
   - 對於 SA-011、SA-062、SA-204：編輯對應的 handoff 檔案，刪除「**暫停：**」行
   - 對於 SA-200、SA-203：建 handoff/archive/ 目錄（如果不存在），將對應的 handoff 檔案移至該目錄，並刪除對應的 swe 分支
2. 已停止的 swe tab：
   - 使用 herdr 命令關閉 swe-1131、swe-1134、swe-1135、swe-1136 對應的 tab
   - 刪除分支 DEVELOP-REGRESS-37237a7-swe-1134（如果存在）
3. 已知缺陷：OMMD-PROVIDER
   - 通知 PM 登錄此缺陷（缺陷編號：OMMD-PROVIDER-001）
   - 等待 PM 建立對應的 handoff 檔案並派工
4. 驗收／回歸環境：
   - 修改 D-023 相關腳本，移除對 ~/.config/litellm-moda/master_key 的讀取
   - 新增提示訊息，指引用戶執行指令以設定 key 或使用 ommd 管理的憑證檔
   - 更新回歸腳本以符合此決議

**Notes:**
- 所有變更必須使用 codemod.py 進行
- 分支刪除操作請先確認分支已合併或不再需要
- 關閉 swe tab 時請確認無重要未保存的工作
- 暫停中的 verify-fail 恢復後，進度推進器應該會重新調度這些任務
