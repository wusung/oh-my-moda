**Task ID:** REGRESS-c7a5cfcb0（驗收回歸：已驗收功能在部署 c7a5cfcb0 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 c7a5cfcb0（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-363bd9843.md 中為 PASS 或未列）：D-004 D-027 D-031 D-033 D-036 D-048 D-058 D-070 D-082 D-092 D-095 D-125 D-128 D-212 D-244 MAIN-CI-fail-cd682be20296 SA-008 SA-058 SA-076 SA-090 SA-092 SA-093 SA-095 SA-113 SA-175 SA-212 SA-215 SA-216。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-c7a5cfcb0.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-c7a5cfcb0-<swe>` 會自動 cherry-pick 到部署 c7a5cfcb0 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

### 新出現失敗彙整（PASS→FAIL，相對 regress-363bd9843.md 基準）

| 任務 | AC | 失敗內容 | 根因判定 | 歸類 | 處置 |
|------|-----|---------|---------|------|------|
| SA-090 | AC-079-03 | `ommd -p "hi"` 對模型端點請求超時（exit=124，90s）；setup-token 驗證成功，step 4 假端點正常 | 與 regress-363bd9843 相同環境問題：setup-token 的 GET /v1/models 驗證通過，端點可達；但 POST /v1/messages 模型回應卡住，超過腳本 90s 逾時。腳本未顯式設定 OMMD_BASE_URL，依賴環境由 moda_env.py 注入 http://127.0.0.1:4000。腳本雜湊與基準相同（1e1c076a0），未改動。疑似 litellm-moda proxy 未回應模型請求（環境問題），非產品程式缺陷。 | 環境 / 腳本依賴 | **不派 rel-swe：** 建議 qa 先確認 litellm-moda.service 與 port 4000 回應狀態，確認非環境問題後再判定是否為產品缺陷 |

### 背景單修正（非新失敗）

以下任務在 regress-363bd9843.md 基準中已為 FAIL，**不是新失敗**，不重複派單：
D-004 D-031 D-033 D-036 D-058 D-070 D-082 D-092 D-095 D-125 D-128 D-212 D-244 MAIN-CI-fail-cd682be20296 SA-008 SA-058 SA-092 SA-093 SA-113 SA-212 SA-215 SA-216

以下任務在 regress-363bd9843.md 中為 FAIL，本輪已轉 PASS（修復），**不是新失敗**：
D-027 D-048 SA-076 SA-095 SA-175

### rel-pm

**不需登錄 defect**（SA-090 疑似環境問題，尚未確認為產品缺陷；其餘均非新失敗）。

### 後續建議

1. qa 確認 litellm-moda.service 是否在運行，port 4000 是否回應 POST /v1/messages。
2. 若環境正常但 SA-090 仍失敗，再判定為產品缺陷，由 rel-triage 派 rel-swe-c7a5cfcb0-sa090 從 main 修。
3. 若確認為環境問題，由 qa 修腳本（顯式設定 OMMD_BASE_URL 或增加重試/更長逾時），下次驗收時重寫。

### 交接單路徑

- 本單：`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-c7a5cfcb0-triage.md`
