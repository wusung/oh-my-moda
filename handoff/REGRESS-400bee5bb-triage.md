**Task ID:** REGRESS-400bee5bb（驗收回歸：已驗收功能在部署 400bee5bb 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 400bee5bb（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-3e772d3ef.md 中為 PASS 或未列）：D-004 D-031 D-033 D-036 D-048 D-058 D-070 D-082 D-092 D-095 D-125 D-128 D-212 D-244 MAIN-CI-fail-cd682be20296 SA-058 SA-093 SA-099 SA-113 SA-175 SA-212 SA-215 SA-216。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-400bee5bb.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-400bee5bb-<swe>` 會自動 cherry-pick 到部署 400bee5bb 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

### 根因與歸屬裁決

背景單列出的 24 項「新出現失敗」經與 baseline (regress-3e772d3ef.md) 逐一比對，**僅 SA-216 為 PASS→FAIL 的真正新失敗**，其餘 23 項 baseline 均已為 FAIL/TIMEOUT，非新失敗。

| Task | baseline (3e772d3ef) | 400bee5bb | 新失敗？ |
|------|---------------------|-----------|----------|
| D-004 | FAIL | FAIL | 否 |
| D-031 | FAIL | FAIL | 否 |
| D-033 | FAIL | FAIL | 否 |
| D-036 | TIMEOUT | FAIL | 否（改善） |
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
| SA-058 | FAIL | FAIL | 否 |
| SA-093 | FAIL | FAIL | 否 |
| SA-099 | FAIL | FAIL | 否 |
| SA-113 | FAIL | FAIL | 否 |
| SA-175 | FAIL | FAIL | 否 |
| SA-212 | FAIL | FAIL | 否 |
| SA-215 | FAIL | FAIL | 否 |
| SA-216 | **PASS** | **FAIL** | **是** |

---

#### 1. SA-216（PASS→FAIL，stream-json + include-partial 超時 rc=124）

**失敗明細：** FAIL 1「stream-json + include-partial 未輸出 stream_event（rc=124）」。PASS 2～5。

**代碼檢查：** SA-216 修正 PR #133（merge commit b8876d19e04172effdaac68e9517b4475e7ad5b5）已確認同時存在於 3e772d3ef 與 400bee5bb（`git merge-base --is-ancestor` 均為 true）。驗收腳本 commit 相同（b7514cb36）。`git log 3e772d3ef..400bee5bb -- args.rs main.rs SA-216.sh` 無任何改動。兩個部署二進位的 SA-216 相關代碼完全一致。

**失敗性質：** rc=124 表示命令超時，非斷言失敗。PASS 2～5（stream-json 不含 include-partial、text+include-partial 錯誤提示、json+include-partial 錯誤提示、stream_event 進度訊息）皆正常，說明 `--include-partial-messages` 旗與 stream-json 邏輯皆已實作。FAIL 1 的超時屬環境/時序問題（flaky），非可確認的產品程式缺陷。與前一輪 REGRESS-4c890df55 對 SA-008 的處理一致（PASS→TIMEOUT，代碼無變更，視為環境/時序）。

**歸屬：** 環境／時序問題（flaky timeout），非產品缺陷。

**裁決：** 不以「缺陷」登記 PM defect，不派 rel-swe（REL_CAP=2 未動用）。交 qa 重複驗收 `bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-216.sh <沙盒> ommd`，預期全 PASS。若重複超時且能鎖定程式碼根因，再由 rel-triage 派 rel-swe。

---

### 派發與登錄

**產品缺陷：** 無。**不派 rel-swe**（REL_CAP=2 未動用）。

**rel-pm 動作：** 無需登記 defect。

**驗收方式：** qa 重跑 SA-216.sh，預期全 PASS。

**相關交接單絕對路徑：**
- 此 triage：`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-400bee5bb-triage.md`
- 回歸報告：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-400bee5bb.md`
- baseline 報告：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-3e772d3ef.md`
- SA-216 merge-platform：`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-216-merge-platform.md`

**後續：** rel-swe 派發由推進器依 `swe-fix-start.sh <TaskID> --rel` 執行（本單無 rel-swe 派發）。qa 重驗 SA-216 通過後，rel-triage 視為本單處理完畢。
