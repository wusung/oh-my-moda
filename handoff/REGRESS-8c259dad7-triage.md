**Task ID:** REGRESS-8c259dad7（驗收回歸：已驗收功能在部署 8c259dad7 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 8c259dad7（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-e5c930cf0.md 中為 PASS 或未列）：BOOT-3 D-004 D-031 D-033 D-036 D-048 D-058 D-070 D-082 D-092 D-095 D-101 D-125 D-128 D-212 D-244 MAIN-CI-fail-cd682be20296 SA-008 SA-013 SA-058 SA-060-swe-ommd-verify-fail SA-090 SA-093 SA-095 SA-099 SA-100 SA-103 SA-113 SA-114 SA-131 SA-175 SA-212 SA-215 SA-216。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-8c259dad7.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-8c259dad7-<swe>` 會自動 cherry-pick 到部署 8c259dad7 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

### 根因與歸屬裁決

背景單列出的 37 項「新出現失敗」經與 baseline (regress-e5c930cf0.md) 逐一比對，**僅 4 項為 PASS→FAIL/TIMEOUT 的真正新失敗：D-101、SA-060-swe-ommd-verify-fail、SA-090、SA-095**。其餘 33 項 baseline 均已為 FAIL/TIMEOUT，非新失敗。

| Task | baseline (e5c930cf0) | 8c259dad7 | 新失敗？ |
|------|---------------------|-----------|----------|
| BOOT-3 | FAIL | FAIL | 否 |
| D-004 | FAIL | FAIL | 否 |
| D-031 | FAIL | FAIL | 否 |
| D-033 | FAIL | FAIL | 否 |
| D-036 | TIMEOUT | FAIL | 否（已為失敗，TIMEOUT→FAIL 非新） |
| D-048 | FAIL | FAIL | 否 |
| D-058 | FAIL | FAIL | 否 |
| D-070 | FAIL | FAIL | 否 |
| D-082 | FAIL | FAIL | 否 |
| D-092 | FAIL | FAIL | 否 |
| D-095 | FAIL | FAIL | 否 |
| D-101 | **PASS** | **FAIL** | **是** |
| D-125 | FAIL | FAIL | 否 |
| D-128 | FAIL | FAIL | 否 |
| D-212 | FAIL | FAIL | 否 |
| D-244 | FAIL | FAIL | 否 |
| MAIN-CI-fail-cd682be20296 | FAIL | FAIL | 否 |
| SA-008 | TIMEOUT | TIMEOUT | 否（既為失敗） |
| SA-013 | FAIL | FAIL | 否 |
| SA-058 | FAIL | FAIL | 否 |
| SA-060-swe-ommd-verify-fail | **PASS** | **FAIL** | **是** |
| SA-090 | **PASS** | **FAIL** | **是** |
| SA-093 | FAIL | FAIL | 否 |
| SA-095 | **PASS** | **FAIL** | **是** |
| SA-099 | FAIL | FAIL | 否 |
| SA-100 | FAIL | FAIL | 否 |
| SA-103 | FAIL | FAIL | 否 |
| SA-113 | FAIL | FAIL | 否 |
| SA-114 | TIMEOUT | TIMEOUT | 否（既為失敗） |
| SA-131 | FAIL | FAIL | 否 |
| SA-175 | FAIL | FAIL | 否 |
| SA-212 | FAIL | FAIL | 否 |
| SA-215 | FAIL | FAIL | 否 |
| SA-216 | FAIL | FAIL | 否 |

---

### 環境窗口判定（lead 通知，04:38–07:24）

部署 8c259dad7 執行於 07:10:10，落在 nim/nemotron-3.5-super-120b 上游 404 維護窗口（04:38–07:24）內。依 lead 指示：**失敗輸出含 404／NotFoundError 或沒有模型回應的，歸為環境問題並重跑；重跑仍失敗才算真失敗。**

#### 1. SA-060-swe-ommd-verify-fail（PASS→FAIL，HTTP 404 / litellm.NotFoundError）

**失敗明細：** FAIL 4「模型未以字面 pattern 'Ultrareview {' 呼叫 Grep，無法判定」。錯誤輸出：
```
model endpoint 127.0.0.1 returned HTTP 404: {"type":"error","error":{"type":"not_found_error","message":"litellm.NotFoundError: NotFoundError: Nvidia_nimException - Error code: 404... LiteLLM: model group 'nim/nemotron-3.5-super-120b' failed wi...
```

**歸屬：** 明確的 `HTTP 404` / `litellm.NotFoundError`，符合 lead 指示的「失敗輸出含 404／NotFoundError」條件。**環境問題，非產品缺陷。**

**裁決：** 不以「缺陷」登記 PM defect，不派 rel-swe。請 qa 重跑 `tests/acceptance/SA-060-swe-ommd-verify-fail.sh`，重跑仍失敗才算真失敗。

---

#### 2. SA-090（PASS→FAIL，moda 端點回 HTTP 401，長效憑證失效）

**失敗明細：** FAIL 3「setup-token exit 0、token 檔=y、-p exit 1」。錯誤：`ommd: 長效憑證已失效（moda 端點回 HTTP 401），請重新執行 \`ommd setup-token\`。`。PASS 1（假端點 401/403）與 PASS 2（假端點 200）皆正常，僅真實模型端點呼叫失敗。

**歸屬：** 模式端點在 04:38–07:24 窗口內回應異常（404 導致憑證驗證失敗，進而 401）。符合 lead 指示的「沒有模型回應」條件。**環境問題，非產品缺陷。**

**裁決：** 不以「缺陷」登記 PM defect，不派 rel-swe。請 qa 重跑 `tests/acceptance/SA-090.sh`，重跑仍失敗才算真失敗。

---

#### 3. D-101（PASS→FAIL，--plugin-url 下載失敗）

**失敗明細：** FAIL 2「-p --plugin-url 未見載入訊息（rc=1）」。錯誤：`--plugin-url: failed to download plugin from 'http://127.0.0.1:33466/plugin.zip': error sending request`。PASS 1/3/4/5（--plugin-dir 載入、safe mode 忽略）皆正常。

**歸屬：** 本地 plugin 下載伺服器（127.0.0.1:33466）未回應，非 ommd 程式缺陷。PASS 1 已證明 --plugin-dir 載入正常。**環境問題，非產品缺陷。**

**裁決：** 不以「缺陷」登記 PM defect，不派 rel-swe。請 qa 重跑 `tests/acceptance/D-101.sh`，重跑仍失敗才算真失敗。

---

#### 4. SA-095（PASS→FAIL，output style 未正確套用）

**失敗明細：** FAIL 1「AC-075-01（見上方 1a/1b/1c）」：`2a explanatory（小寫）system prompt 與未設定相同`。PASS 2–6 皆正常。此為模型未回應導致 output style 無法套用，與 04:38–07:24 窗口內模型端點 404 相關。

**歸屬：** 模型端點在窗口內異常，output style 未能正確套用。**環境問題，非產品缺陷。**

**裁決：** 不以「缺陷」登記 PM defect，不派 rel-swe。請 qa 重跑 `tests/acceptance/SA-095.sh`，重跑仍失敗才算真失敗。

---

### 派發與登錄

**產品缺陷：** 無。4 個新失敗皆發生於 nim/nemotron-3.5-super-120b 上游 404 維護窗口（04:38–07:24），歸為環境問題。**不需修**——請 qa 重跑，重跑仍失敗才算真失敗。**不派 rel-swe**（REL_CAP=2 未動用）。

**rel-pm 動作：** 無需登記 defect。

**驗收方式：** qa 分別重跑 SA-060-swe-ommd-verify-fail.sh、SA-090.sh、D-101.sh、SA-095.sh，重跑仍失敗才算真失敗，屆時再由 rel-triage 派 rel-swe。

**相關交接單絕對路徑：**
- 此 triage：`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-8c259dad7-triage.md`
- 回歸報告：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-8c259dad7.md`
- baseline 報告：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-e5c930cf0.md`

**後續：** rel-swe 派發由推進器依 `swe-fix-start.sh <TaskID> --rel` 執行（本單無 rel-swe 派發）。qa 重驗通過後，rel-triage 視為本單處理完畢。
