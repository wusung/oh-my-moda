**Task ID:** OMMD-CONFIG-model-name
**From:** triage（wD:pF8）
**To:** pm（wD:pW）
**Background:** ommd 持續顯示錯誤「model endpoint 127.0.0.1 returned HTTP 400: Invalid model name passed in model=moda」，詳見 docs/bootstrap/ommd-watch.md 多個條目（2026-12-06 13:02 起始、21:22、21:27 等）。此錯誤阻礙 ommd 正常呼叫模型 API，導致 swe-ommd 試跑失敗（agent_status 顯示 done 但無實際工作進展）。
**Scope:** 調查 ommd 配置，確認為何傳遞無效模型名稱「moda」給 API endpoint。
**Acceptance Criteria:** 
1. 確認 ommd 正確讀取模型配置
2. 驗證 ommd 不再傳遞無效模型名稱
3. swe-ommd 能成功啟動並處理任務
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/docs/bootstrap/ommd-watch.md
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/bootstrap/ommd-watch.md，確認錯誤模式
2. 檢查 ommd 原始碼中模型名稱傳遞邏輯（特別是 crates/oh-my-moda-cli/src/main.rs 或相關設定讀取）
3. 若確認為配置錯誤，提供修正建議
**Notes:** 此為阻塞 ommd 功能的配置缺陷，優先度最高（擋部署）。請登錄 defect 以追蹤此問題（Source=defect）。

## Reply

**Decision:** 經事實核對 ommd-watch.md 紀錄，確認 ommd 在多個 swe-ommd 試跑（SA-002, SA-209 等）中持續傳遞無效模型名稱「moda」給 127.0.0.1 API endpoint，收到 HTTP 400 錯誤。此為 ommd 配置缺陷，非特定任務代碼問題，阻礙 ommd 基本功能。請 PM 登錄 defect（Source=defect）以追蹤此問題，優先度最高（擋部署），待修復後 develop 可恢復綠營。

**派給誰:** PM

**交接單路徑:** N/A (僅請 PM 登錄 defect)

**預計驗證方式:** PM 登錄 defect 後，lead 可依需求排程修復；修復後需於 develop 上重新執行完整測試以確保 ommd 不再傳遞無效模型名稱。