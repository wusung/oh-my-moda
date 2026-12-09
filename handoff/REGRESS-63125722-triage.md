**Task ID:** REGRESS-63125722（驗收回歸：已驗收功能在部署 63125722 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** triage（wD:pF8）
**Background:** 部署 63125722（/home/ubuntu/.cargo/bin/ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-4026124.md 中為 PASS 或未列）：D-005 SA-153。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-63125722.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 PM 登錄 defect 並派 swe 從 main 修、走批次（修正分支命名 `REGRESS-63125722-<swe>` 會自動 cherry-pick 到部署 63125722 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> /home/ubuntu/.cargo/bin/ommd`。

## Reply
**AGENTS.md:** hash=6d89fb187d56de909efe5d5e896a4df999ce20208526b1d538a9af24323816c1, 行數=31
**Decision:** 已失效，規則15稽核，結案。
**派給誰:** 無需派工（已結案）
**交接單路徑:** N/A
**預計驗證方式:** 
- 無需驗證（已結案），
