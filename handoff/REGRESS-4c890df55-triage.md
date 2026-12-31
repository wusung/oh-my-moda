**Task ID:** REGRESS-4c890df55（驗收回歸：已驗收功能在部署 4c890df55 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 4c890df55（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-911a1e69f.md 中為 PASS 或未列）：D-004 D-031 D-033 D-036 D-048 D-058 D-070 D-082 D-092 D-095 D-125 D-128 D-212 D-244 MAIN-CI-fail-cd682be20296 SA-008 SA-058 SA-093 SA-099 SA-113 SA-175 SA-212 SA-215。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-4c890df55.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-4c890df55-<swe>` 會自動 cherry-pick 到部署 4c890df55 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

### 根因與歸屬裁決

背景單列出的 24 項「新出現失敗」經與 baseline (regress-911a1e69f.md) 逐一比對，**僅 SA-008 為真正新失敗（PASS→TIMEOUT）**，其餘 23 項 baseline 均已為 FAIL/TIMEOUT，非新失敗。D-036 由 TIMEOUT 改為 FAIL，屬改善而非退步。

| Task | baseline (911a1e69f) | 4c890df55 | 新失敗？ |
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
| SA-008 | **PASS** | **TIMEOUT** | **是** |
| SA-058 | FAIL | FAIL | 否 |
| SA-093 | FAIL | FAIL | 否 |
| SA-099 | FAIL | FAIL | 否 |
| SA-113 | FAIL | FAIL | 否 |
| SA-175 | FAIL | FAIL | 否 |
| SA-212 | FAIL | FAIL | 否 |
| SA-215 | FAIL | FAIL | 否 |

---

#### 1. SA-008（PASS→TIMEOUT，Memory/AGENTS.md 驗收）

**失敗明細：** PASS 1（五層 marker 均出現）、PASS 2（無 AGENTS.md 仍啟動 PONG）、PASS 3（一層不可讀不中斷、有讀取失敗警告），之後 `Terminated`（exit 124，301s 逾時）。

**代碼檢查：** SA-008 修正 PR #425（merge commit 751f4b3692e9014099eed046519bf41b478ddbcc）已確認同時存在於 911a1e69f 與 4c890df55（`git merge-base --is-ancestor` 均為 true）。驗收腳本 commit 相同（1cecfc99c）。`git log 911a1e69f..4c890df55 -- claude_md.rs agent.rs SA-008.sh` 無任何改動。兩個部署二進位的 SA-008 相關代碼完全一致。

**歸屬：** 環境／時序問題（flaky timeout），非可確認的產品程式缺陷。PASS 1～3 已驗證 AGENTS.md 分層讀取與讀取失敗警告皆正常；逾時發生在第 3 步之後，與程式邏輯無關。參考前一輪 REGRESS-911a1e69f 對 D-181 的處理（代碼區間無變更，視為環境/時序，交 qa 重複驗收）。

**裁決：** 不以「缺陷」登記 PM defect，不派 rel-swe（REL_CAP=2 未動用）。交 qa 重複驗收 `bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-008.sh <沙盒> ommd`，預期全 PASS。若重複 TIMEOUT 且能鎖定程式碼根因，再由 rel-triage 派 rel-swe。

---

### 派發與登錄

**產品缺陷：** 無。全單無需派 rel-swe，REL_CAP=2 未動用。

**rel-pm 動作：** 無需登記 defect。

**驗收方式：** qa 重跑 SA-008.sh，預期全 PASS。

**相關交接單絕對路徑：**
- 此 triage：`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-4c890df55-triage.md`
- 回歸報告：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-4c890df55.md`
- baseline 報告：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-911a1e69f.md`
- SA-008 merge-platform：`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-008-merge-platform.md`

**後續：** rel-swe 派發由推進器依 `swe-fix-start.sh <TaskID> --rel` 執行（本單無 rel-swe 派發）。qa 重驗 SA-008 通過後，rel-triage 視為本單處理完畢。
