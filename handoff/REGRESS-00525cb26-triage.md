**Task ID:** REGRESS-00525cb26（驗收回歸：已驗收功能在部署 00525cb26 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 00525cb26（/home/ubuntu/.cargo/bin/ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-82b21a054.md 中為 PASS 或未列）：SA-176。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-00525cb26.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-00525cb26-<swe>` 會自動 cherry-pick 到部署 00525cb26 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> /home/ubuntu/.cargo/bin/ommd`。

## Reply

**triage（2026-12-20 12:00）裁決：非回歸，腳本脆弱，不派 swe、不登錄 defect。**
- 報告失敗：`FAIL 12 /resume picker 不符（對照列出=0 picker=0 保留列出=0 已刪出現=0）`，伴隨 10 次 `SA-176.sh: line 201: printf: write error: Broken pipe`——連對照組（cleanupPeriodDays=100，不刪任何檔）也是 0，表示互動 ommd 在餵輸入前就結束／未畫出畫面，與 sweep 邏輯無關。
- 前次 PASS 不可比：#12 是 qa 於 95703f67f（10:31）新加的 PTY 實操（`script -qec` ＋固定 sleep 4/1/3 秒），前一份報告用的是 f4d294da7 版（#12 為 SKIP）。
- 重跑：部署執行檔 /home/ubuntu/.cargo/bin/ommd（00525cb26），新沙盒 /home/ubuntu/Workspace/ommd-sandbox/triage-regress-176-115909，`moda_env.py bash tests/acceptance/SA-176.sh`：`PASS 12 /resume picker：保留 session（bbbb0012 KEEPNAME0012）列出、已刪 session（aaaa0012 EXPNAME0012）未列出；對照組（100 天）有列出`，Broken pipe 0 次；對照組 picker 列出 aaaa0012 EXPNAME0012，實驗組未列出。
- 根因：#12 以固定秒數等待互動畫面，回歸時 40 餘支腳本連跑、主機負載高，ommd 啟動或 script 讀端時序跑掉即整段落空。
- qa（下次驗收時改）：#12 改為輪詢等待 `Resume which session` 出現再送 `\r`／`/exit`（或延長等待並在對照組為 0 時判 SKIP「互動畫面未出現」而非 FAIL）。

**不需修：** 00525cb26 無 SA-176 回歸；#12 腳本時序交 qa。
