**Task ID:** REGRESS-418e683be（驗收回歸：已驗收功能在部署 418e683be 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 418e683be（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-ffe175fc0.md 中為 PASS 或未列）：D-004 D-005 D-031 D-033 D-036 D-048 D-058 D-070 D-082 D-092 D-095 D-125 D-128 D-212 D-244 MAIN-CI-fail-cd682be20296 SA-013 SA-058 SA-093 SA-099 SA-100 SA-113 SA-131 SA-175 SA-212 SA-215 SA-242。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-418e683be.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-418e683be-<swe>` 會自動 cherry-pick 到部署 418e683be 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

### 根因與歸屬裁決

背景單列出的 26 項「新出現失敗」經與 baseline (regress-ffe175fc0.md) 逐一比對，**僅 1 項為 PASS→FAIL 的真正新失敗：D-005**。其餘 25 項 baseline 均已為 FAIL，非新失敗。

| Task | baseline (ffe175fc0) | 418e683be | 新失敗？ |
|------|---------------------|-----------|----------|
| D-004 | FAIL | FAIL | 否 |
| D-005 | **PASS** | **FAIL** | **是** |
| D-031 | FAIL | FAIL | 否 |
| D-033 | FAIL | FAIL | 否 |
| D-036 | FAIL | TIMEOUT | 否（非 PASS→FAIL） |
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
| MAIN-CI-fail-cd682be20296 | (未列) | (未列) | 否 |
| SA-013 | FAIL | FAIL | 否 |
| SA-058 | FAIL | FAIL | 否 |
| SA-093 | FAIL | FAIL | 否 |
| SA-099 | FAIL | FAIL | 否 |
| SA-100 | FAIL | FAIL | 否 |
| SA-113 | FAIL | FAIL | 否 |
| SA-131 | FAIL | FAIL | 否 |
| SA-175 | FAIL | FAIL | 否 |
| SA-212 | FAIL | FAIL | 否 |
| SA-215 | FAIL | FAIL | 否 |
| SA-242 | FAIL | FAIL | 否 |

額外發現但 **已於前一輪 REGRESS 處理為環境/時序問題**（非本輪新產品缺陷）：BOOT-3、D-027、SA-114（PASS→FAIL，未在本輪背景單列出）。

---

#### 1. D-005（PASS→FAIL，環境問題：gh 未登入）

**失敗明細：**
- `FAIL 2 CI 查詢錯誤（CI ERROR gh 未登入），無可用 CI 證據`

D-005.sh 第 2 步驟呼叫 `scripts/ci-result.sh --sha "$DEPLOY_HASH" --require '' --timeout 0`，該腳本會先執行 `gh auth status`；失敗時印出 `CI ERROR gh 未登入` 並 exit 3（`ci-result.sh:61`）。QA 沙箱未設定 `gh` 認證，故無法查詢 GitHub Actions CI 結果，步驟 2 判 FAIL。**這不是 ommd 程式碼回歸**，也與部署 418e683be 無關——D-005 其餘步驟（flag 受理、環境變數受理）皆 PASS，證明 binary 本身正常。

**歸屬：** `gh 未登入` 屬沙箱環境設定缺失，非產品缺陷。兩部署間無 D-005 相關代碼變更（D-005.sh 與 ci-result.sh 皆未在 ffe175fc0..418e683be 間變動）。

**裁決：** 不以「缺陷」登記 PM defect，不派 rel-swe（REL_CAP=2 未動用）。請 qa 在 `gh auth login` 後重跑 `tests/acceptance/D-005.sh`，重跑仍失敗才算真失敗。

---

### 派發與登錄

**產品缺陷：** 無。列出的 26 項中僅 D-005 為 PASS→FAIL，歸為 `gh 未登入` 的環境問題。**不需修**——請 qa 重跑，重跑仍失敗才算真失敗。**不派 rel-swe**。

**rel-pm 動作：** 無需登記 defect。

**驗收方式：** qa 重跑 D-005.sh（需先以 `gh auth login` 設定 GitHub 認證），重跑仍失敗才算真失敗，屆時再由 rel-triage 派 rel-swe。

**相關交接單絕對路徑：**
- 此 triage：`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-418e683be-triage.md`
- 回歸報告：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-418e683be.md`
- baseline 報告：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-ffe175fc0.md`

**後續：** qa 重驗通過後，rel-triage 視為本單處理完畢。
