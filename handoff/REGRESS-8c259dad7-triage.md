**Task ID:** REGRESS-8c259dad7（驗收回歸：已驗收功能在部署 8c259dad7 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 8c259dad7（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-e5c930cf0.md 中為 PASS 或未列）：BOOT-3 D-004 D-031 D-033 D-036 D-048 D-058 D-070 D-082 D-092 D-095 D-101 D-125 D-128 D-212 D-244 MAIN-CI-fail-cd682be20296 SA-008 SA-013 SA-058 SA-060-swe-ommd-verify-fail SA-090 SA-093 SA-095 SA-099 SA-100 SA-103 SA-113 SA-114 SA-131 SA-175 SA-212 SA-215 SA-216。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-8c259dad7.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-8c259dad7-<swe>` 會自動 cherry-pick 到部署 8c259dad7 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply
