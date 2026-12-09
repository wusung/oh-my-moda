**Task ID:** REGRESS-35de844（驗收回歸：已驗收功能在部署 35de844 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** triage（wD:pF8）
**Background:** 部署 35de844（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 無 中為 PASS 或未列）：D-023。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-35de844.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 PM 登錄 defect 並派 swe 修；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply
**AGENTS.md:** hash=83a06094f5672e2f9bd4511d621ca426a4736407, 行數=31
**Decision:** 經事實核對，驗收腳本 D-023.sh 中的檢查邏輯不符合 REQ-200 互動工具呼叫規格。該腳本在檢查 AC-200-01 時，錯誤地要求工具呼叫標頭後必須接著空行（即無第二行內容），但依據 FR-200-02，工具呼標頭後應直接印出結果摘要（⎿ 區塊），無需空行。實際測試中，ommd 正確印出「● Bash(ls -la)」標頭後隨即跟隨結果摘要（⎿ total 68 ...），因此腳本判定失敗。實際工具呼叫渲染功能正常，無需修改 ommd 程式碼。
**派給誰:** QA（wD:p0）
**交接單路徑:** /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-35de844-triage.md
**預計驗證方式:** QA 修正腳本後，重新執行驗收腳本應該會通過 AC-200-01。
