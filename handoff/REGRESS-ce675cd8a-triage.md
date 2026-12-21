**Task ID:** REGRESS-ce675cd8a（驗收回歸：已驗收功能在部署 ce675cd8a 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 ce675cd8a（/home/ubuntu/.local/state/oh-my-moda/lines/v0.8.0/bin/ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-05f4f5c8d.md 中為 PASS 或未列）：D-022 D-027 D-028 D-033 D-036 D-057 SA-008 SA-013 SA-016 SA-060 SA-065 SA-078 SA-081 SA-084 SA-090 SA-096 SA-103 SA-104 SA-107 SA-111 SA-172 SA-202 SA-213 SA-215 SA-216 SA-221 SA-242。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-ce675cd8a.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-ce675cd8a-<swe>` 會自動 cherry-pick 到部署 ce675cd8a 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> /home/ubuntu/.local/state/oh-my-moda/lines/v0.8.0/bin/ommd`。

## Reply
