**Task ID:** REGRESS-356c8b7fe（驗收回歸：已驗收功能在部署 356c8b7fe 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 356c8b7fe（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-7eb393a5a.md 中為 PASS 或未列）：D-004 D-031 D-033 D-036 D-050 D-116 MAIN-CI-fail-cd682be20296 SA-008 SA-058 SA-092 SA-099 SA-103 SA-113 SA-212 SA-215 SA-217 SA-250。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-356c8b7fe.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-356c8b7fe-<swe>` 會自動 cherry-pick 到部署 356c8b7fe 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

### Lead 補充：4 項同一已知根因，不要另立 defect（2026-12-29）

| 任務 | 判定 |
|---|---|
| SA-217、SA-250（`qa-custom`）、SA-215 第 1 點 | 已知退步：SA-035 第 1 段（`b7d10d8f8` 起）不登記舊格式的 `--agents`（陣列、含 `name` 的單一物件），stderr 為 `deprecated --agents format`。第 2 段（swe-20262556，`SA-035-swe-20262556` 分支，尚未合入）已恢復登記。歸 SA-035，合入部署後重跑 |
| D-050 第 6 點（`d050-custom` 不在 enum） | 症狀相同，很可能同一根因；請核對腳本傳入的 `--agents` 是否為舊格式再歸屬 |
| SA-215 第 2、3 點 | 錯誤訊息已依 REQ-035 改為 `--agents file not found: …`、`Invalid --agents configuration:`，結束碼仍為 1、沒有送出請求。屬腳本期望值過時，交 qa 更新 |

SA-113 第 3 點：腳本要求提示含 `/compact`，但現行 `autocompact` 測試明定不提示 `/compact`；請核對後交 qa 或歸 SA-347 批次 2。其餘項目 lead 未判定，照程序處理。
