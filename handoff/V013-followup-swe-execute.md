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
