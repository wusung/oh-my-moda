**Task ID:** REGRESS-6444bde（驗收回歸：已驗收功能在部署 6444bde 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** triage（wD:pF8）
**Background:** 部署 6444bde（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 無 中為 PASS 或未列）：D-023。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-6444bde.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 PM 登錄 defect 並派 swe 修；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply
**AGENTS.md:** hash=83a06094f5672e2f9bd4511d621ca426a4736407, 行數=31

**不需修：** coordinator 2026-12-07 查證——不是 v0.1.3 回歸（使用者指示 v0.1.3 全由 coordinator 處理，不交 triage）。
1. D-023 check 1 在 35de844（v0.1.2）的回歸同樣 FAIL；先前誤判為「新出現」，是因為 regress-acceptance.sh 的報告目錄 oh-my-moda/docs/bootstrap/ 不存在，報告從未寫出（已修：先 mkdir -p）。
2. 失敗原因是環境：回歸環境沒有 ommd key，沙盒內 ommd 回「no API key configured」；手動帶 .env TOKEN 時，本機 litellm 查 /v1/models 回 HTTP 400「No connected db」，ommd.prev（0.1.2）與 ommd（0.1.3）結果相同。
3. 腳本本身不穩定：以提示詞「go」期待模型呼叫 Bash，模型不一定會呼叫。下次 qa 驗收 D-023 時改成明確要求執行指令。
待辦（交使用者決定）：回歸／驗收腳本的 ommd key 接線與本機 litellm 的 DB 狀態。
