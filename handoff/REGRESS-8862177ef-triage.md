**Task ID:** REGRESS-8862177ef（驗收回歸：已驗收功能在部署 8862177ef 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 8862177ef（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-418e683be.md 中為 PASS 或未列）：D-004 D-031 D-033 D-036 D-048 D-058 D-070 D-082 D-092 D-095 D-125 D-128 D-212 D-244 MAIN-CI-fail-cd682be20296 SA-013 SA-058 SA-093 SA-099 SA-100 SA-113 SA-131 SA-175 SA-212 SA-215 SA-242。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-8862177ef.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-8862177ef-<swe>` 會自動 cherry-pick 到部署 8862177ef 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

**不需修：** 部署 8862177ef 沒有弄壞任何項目，不派 rel-swe。對上一份 `regress-418e683be.md`，PASS→非 PASS 為 0 項；列出的 26 項在上一份就已是 FAIL／TIMEOUT。BOOT-3、D-005、D-027、SA-114 轉為 PASS。

### 26 項歸屬

依 `/home/ubuntu/Workspace/oh-my-moda/docs/qa/REGRESS-summary-20261231.md`（受測版 f6b02cfa8）：

- **25 項腳本過時**：交 qa，單 `/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-8862177ef-scripts-qa.md`。
- **SA-099 第 5 項（產品缺陷，P2）**：`/context all` 列表模式長路徑不換行。2026-12-31 在部署版 9e9f5210c 重現（`COLUMNS=60`，`project AGENTS.md:` 明細行寬 140 欄）。PM 已登錄 `D-374`（Pending、Low、lead），不是本次部署引入、不擋出版，由 lead 排程。同支第 4 項屬腳本過時。

### 為何每輪重開

`scripts/py/regress_line.py` 的 `regressed()`：基準列為 FAIL／TIMEOUT，但同一版腳本先前曾 PASS，就「仍算新失敗」。腳本更新前，這批項目每次部署都會再開 REGRESS 單。
