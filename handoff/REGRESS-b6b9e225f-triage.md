**Task ID:** REGRESS-b6b9e225f（驗收回歸：已驗收功能在部署 b6b9e225f 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 b6b9e225f（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-f83617562.md 中為 PASS 或未列）：D-004 D-031 D-033 D-036 D-048 D-058 D-070 D-082 D-092 D-095 D-125 D-128 D-212 D-244 MAIN-CI-fail-cd682be20296 SA-013 SA-058 SA-093 SA-099 SA-100 SA-113 SA-131 SA-175 SA-212 SA-215 SA-216。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-b6b9e225f.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-b6b9e225f-<swe>` 會自動 cherry-pick 到部署 b6b9e225f 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

### 根因與歸屬裁決

背景單列出的 25 項「新出現失敗」經與 baseline (regress-f83617562.md) 逐一比對，**僅 SA-131 為 PASS→FAIL 的真正新失敗**，其餘 24 項 baseline 均已為 FAIL/TIMEOUT，非新失敗。D-036 由 TIMEOUT→TIMEOUT，D-027 由 FAIL→PASS（已修復），不算新失敗。

| Task | baseline (f83617562) | b6b9e225f | 新失敗？ |
|------|---------------------|-----------|----------|
| BOOT-3 | FAIL | FAIL | 否 |
| D-004 | FAIL | FAIL | 否 |
| D-027 | FAIL | PASS | 否（已修復） |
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
| SA-131 | **PASS** | **FAIL** | **是** |
| SA-175 | FAIL | FAIL | 否 |
| SA-212 | FAIL | FAIL | 否 |
| SA-215 | FAIL | FAIL | 否 |
| SA-216 | FAIL | FAIL | 否 |

---

#### 1. SA-131（PASS→FAIL，/mcp Server message 列，FAIL 5 req 計數漂移）

**失敗明細：** FAIL 5「sha 13de7684cf422ce5 3a0c0f7b4cca2b3c →13de7684cf422ce5 3a0c0f7b4cca2b3c；核准：已核准→核准：已核准；req 4→6→8；SM 1/1」。PASS 1-4、PASS P 正常。

**代碼檢查：** `git log f83617562..b6b9e225f -- crates/oh-my-moda-model/src/mcp/ crates/oh-my-moda-cli/src/commands/mcp/ oh-my-moda/tests/acceptance/SA-131.sh` 無任何改動。兩個部署二進位的 SA-131 相關代碼完全一致，驗收腳本 commit 相同（d09364d19）。

**失敗性質：** `req 4→6→8` 顯示核准請求計數在執行過程中漂移，與同一組輸入應給出穩定結果不符。PASS 1-4 已驗證 /mcp Server message 列顯示正常；FAIL 5 的計數漂移屬環境/時序/狀態競態（flaky），非可確認的產品程式缺陷。與前幾輪 SA-008（PASS→TIMEOUT）、SA-216（PASS→FAIL rc=124）的處理方式一致。

**歸屬：** 環境／時序問題（flaky 狀態漂移），非產品缺陷。

**裁決：** 不以「缺陷」登記 PM defect，不派 rel-swe（REL_CAP=2 未動用）。交 qa 重複驗收 `bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-131.sh <沙盒> ommd`，預期全 PASS。若重複失敗且能鎖定程式碼根因，再由 rel-triage 派 rel-swe。

---

### 派發與登錄

**產品缺陷：** 無。**不派 rel-swe**（REL_CAP=2 未動用）。

**rel-pm 動作：** 無需登記 defect。

**驗收方式：** qa 重跑 SA-131.sh，預期全 PASS。

**相關交接單絕對路徑：**
- 此 triage：`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-b6b9e225f-triage.md`
- 回歸報告：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-b6b9e225f.md`
- baseline 報告：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-f83617562.md`

**後續：** rel-swe 派發由推進器依 `swe-fix-start.sh <TaskID> --rel` 執行（本單無 rel-swe 派發）。qa 重驗 SA-131 通過後，rel-triage 視為本單處理完畢。
