**Task ID:** REGRESS-e5c930cf0（驗收回歸：已驗收功能在部署 e5c930cf0 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 e5c930cf0（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-b6b9e225f.md 中為 PASS 或未列）：BOOT-3 D-004 D-031 D-033 D-036 D-048 D-058 D-070 D-082 D-092 D-095 D-125 D-128 D-212 D-244 MAIN-CI-fail-cd682be20296 SA-013 SA-058 SA-093 SA-099 SA-100 SA-113 SA-114 SA-131 SA-175 SA-212 SA-215 SA-216。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-e5c930cf0.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-e5c930cf0-<swe>` 會自動 cherry-pick 到部署 e5c930cf0 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

### 根因與歸屬裁決

背景單列出的 25 項「新出現失敗」經與 baseline (regress-b6b9e225f.md) 逐一比對，**全部已為 FAIL/TIMEOUT，無任一 PASS→FAIL/TIMEOUT 的真正新失敗**。部署 e5c930cf0 未引入任何新回歸。

| Task | baseline (b6b9e225f) | e5c930cf0 | 新失敗？ |
|------|---------------------|-----------|----------|
| BOOT-3 | FAIL | FAIL | 否 |
| D-004 | FAIL | FAIL | 否 |
| D-031 | FAIL | FAIL | 否 |
| D-033 | FAIL | FAIL | 否 |
| D-036 | TIMEOUT | TIMEOUT | 否（既為失敗） |
| D-048 | FAIL | FAIL | 否 |
| D-058 | FAIL | FAIL | 否 |
| D-070 | FAIL | FAIL | 否 |
| D-082 | FAIL | FAIL | 否 |
| D-092 | FAIL | FAIL | 否 |
| D-095 | FAIL | FAIL | 否 |
| D-125 | FAIL | FAIL | 否 |
| D-128 | FAIL | FAIL | 否 |
| D-212 | FAIL | FAIL | 否 |
| D-244 | FAIL | FAIL | 否 |
| MAIN-CI-fail-cd682be20296 | FAIL | FAIL | 否 |
| SA-013 | FAIL | FAIL | 否 |
| SA-058 | FAIL | FAIL | 否 |
| SA-093 | FAIL | FAIL | 否 |
| SA-099 | FAIL | FAIL | 否 |
| SA-100 | FAIL | FAIL | 否 |
| SA-113 | FAIL | FAIL | 否 |
| SA-114 | TIMEOUT | TIMEOUT | 否（既為失敗） |
| SA-131 | FAIL | FAIL | 否 |
| SA-175 | FAIL | FAIL | 否 |
| SA-212 | FAIL | FAIL | 否 |
| SA-215 | FAIL | FAIL | 否 |
| SA-216 | FAIL | FAIL | 否 |

**判定：** 背景單所列皆為既有失敗（baseline 已為 FAIL/TIMEOUT），非本次部署 e5c930cf0 引入。

---

### 派發與登錄

**產品缺陷：** 無。**不需修**——背景單列出的 25 項皆為既有失敗，baseline 無 PASS→FAIL/TIMEOUT，**不派 rel-swe**（REL_CAP=2 未動用）。

**rel-pm 動作：** 無需登記 defect。

**驗收方式：** 無需重驗（無新失敗）。

**相關交接單絕對路徑：**
- 此 triage：`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-e5c930cf0-triage.md`
- 回歸報告：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-e5c930cf0.md`
- baseline 報告：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-b6b9e225f.md`

**後續：** rel-triage 視為本單處理完畢。既有失敗若需跟進，應以各自任務的獨立交接單處理，不列入本 REGRESS 單。
