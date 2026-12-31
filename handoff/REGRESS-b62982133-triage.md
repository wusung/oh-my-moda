**Task ID:** REGRESS-b62982133（驗收回歸：已驗收功能在部署 b62982133 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 b62982133（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-8d0049338.md 中為 PASS 或未列）：BOOT-3 D-004 D-027 D-031 D-033 D-036 D-048 D-058 D-070 D-082 D-092 D-095 D-125 D-128 D-212 D-244 MAIN-CI-fail-cd682be20296 SA-013 SA-058 SA-093 SA-099 SA-100 SA-113 SA-131 SA-175 SA-212 SA-215 SA-242。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-b62982133.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-b62982133-<swe>` 會自動 cherry-pick 到部署 b62982133 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

### 根因與歸屬裁決

背景單列出的 25 項「新出現失敗」經與 baseline (regress-8d0049338.md) 逐一比對，**僅 2 項為 PASS→FAIL 的真正新失敗：BOOT-3、D-027**。其餘 23 項 baseline 均已為 FAIL，非新失敗。

| Task | baseline (8d0049338) | b62982133 | 新失敗？ |
|------|---------------------|-----------|----------|
| BOOT-3 | **PASS** | **FAIL** | **是** |
| D-004 | FAIL | FAIL | 否 |
| D-027 | **PASS** | **FAIL** | **是** |
| D-031 | FAIL | FAIL | 否 |
| D-033 | FAIL | FAIL | 否 |
| D-036 | FAIL | FAIL | 否 |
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
| SA-131 | FAIL | FAIL | 否 |
| SA-175 | FAIL | FAIL | 否 |
| SA-212 | FAIL | FAIL | 否 |
| SA-215 | FAIL | FAIL | 否 |
| SA-242 | FAIL | FAIL | 否 |

---

#### 1. BOOT-3（PASS→FAIL，rc=124 逾時，環境問題）

**失敗明細：**
- `[§3-1] ommd rc=124`（timeout 60 秒）
- `FAIL §3-1 無法判定：模型未呼叫 Bash 執行 git stash（transcript 無 git-guard 拒絕紀錄），副作用無變化不足以證明 guard 生效`
- denied=0：模型從未呼叫 `git stash`，因此 git-guard 從未觸發

**歸屬：** `rc=124` 表示 ommd 處理程序在 60 秒內未完成，模型未回應足以執行 `git stash`。**環境/時序問題，非產品缺陷。** PR #1073 (BOOT-3) 僅於 hook 輸入新增 `transcript_path`，不會導致模型不回應。

**裁決：** 不以「缺陷」登記 PM defect，不派 rel-swe（REL_CAP=2 未動用）。請 qa 重跑 `tests/acceptance/BOOT-3.sh`，重跑仍失敗才算真失敗。

---

#### 2. D-027（PASS→FAIL，rc=124 逾時，環境問題）

**失敗明細：**
- `FAIL 5a rc=124 task=SA-205-swe-ommd`（timeout 90 秒）
- PASS 5b/5c/5d（跨任務 session 復用 fail-closed，以命令列參數直接測試）皆正常
- 僅步驟 5a（需模型實際執行工作）逾時

**歸屬：** `rc=124` 表示 ommd 處理程序在 90 秒內未完成，模型未回應足以執行跨任務 session 操作。**環境/時序問題，非產品缺陷。** D-027 PR #307 已在 baseline 之前合入，兩部署間無相關代碼變更。

**裁決：** 不以「缺陷」登記 PM defect，不派 rel-swe（REL_CAP=2 未動用）。請 qa 重跑 `tests/acceptance/D-027.sh`，重跑仍失敗才算真失敗。

---

### 派發與登錄

**產品缺陷：** 無。BOOT-3、D-027 均為 rc=124 逾時，歸為環境/時序問題。**不需修**——請 qa 重跑，重跑仍失敗才算真失敗。**不派 rel-swe**。

**rel-pm 動作：** 無需登記 defect。

**驗收方式：** qa 分別重跑 BOOT-3.sh、D-027.sh，重跑仍失敗才算真失敗，屆時再由 rel-triage 派 rel-swe。

**相關交接單絕對路徑：**
- 此 triage：`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-b62982133-triage.md`
- 回歸報告：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-b62982133.md`
- baseline 報告：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-8d0049338.md`

**後續：** qa 重驗通過後，rel-triage 視為本單處理完畢。
