**Task ID:** REGRESS-b231734ff（驗收回歸：已驗收功能在部署 b231734ff 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 b231734ff（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-c7a5cfcb0.md 中為 PASS 或未列）：D-004 D-027 D-031 D-033 D-036 D-048 D-058 D-070 D-082 D-092 D-095 D-125 D-128 D-212 D-244 MAIN-CI-fail-cd682be20296 SA-058 SA-092 SA-093 SA-113 SA-175 SA-212 SA-215。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-b231734ff.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-b231734ff-<swe>` 會自動 cherry-pick 到部署 b231734ff 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

### 根因與歸屬裁決

本次與 baseline (regress-c7a5cfcb0.md) 比對，確認 3 個真正新失敗（PASS→FAIL/TIMEOUT）：D-081-ext、D-181、D-245。其他列出的任務要么 baseline 已為 FAIL，要么已修復（FAIL→PASS），不算新失敗。

---

#### 1. D-081-ext（PASS→FAIL，stream-json result.total_cost_usd 與 ommd usage Estimated cost 不一致）

**根因：** 兩條成本計算路徑不一致，差異正好等於 `DATA_RESIDENCY_FACTOR = 1.1`（`0.009 × 1.1 = 0.0099`）。

- `result.total_cost_usd`（stream-json / `-p --output-format stream-json`）：經 `run_cost_usd`（`oh-my-moda/crates/oh-my-moda-config/src/run_cost.rs:43-51`），**不乘** `DATA_RESIDENCY_FACTOR`（1.1）。
- ommd usage "Estimated cost"：經 `estimated_cost_usd`（`oh-my-moda/crates/oh-my-moda-config/src/price_table.rs:132-134`），**乘** `DATA_RESIDENCY_FACTOR`（1.1）。

數字驗證（X2，單一請求 1500 input / 300 output，claude-sonnet-4.5）：list cost = 0.009；stream-json 顯示 `result.total_cost_usd=0.009`；ommd usage 顯示 `Estimated cost $0.0099`。

引入該差異的 commit：`aa031bbf7` / `e202fe3a6`（SA-034，`-p` 支援 `--max-budget-usd`，花費改為實際估算）及相關 `a29807ed2`（D-324 D-279）、`3795bcd1a`（D-238）。均在 c7a5cfcb0..b231734ff 區間內。

**歸屬：** 產品缺陷（implementation defect）。

**裁決：** 統一兩條路徑，由 lead/pm 裁決是 `run_cost_usd` 補上 `* DATA_RESIDENCY_FACTOR` 還是 `estimated_cost_usd` 去掉 `* DATA_RESIDENCY_FACTOR`，並同步更新 `run_cost.rs` 與 `price_table.rs` 的註解契約。參考 AGENTS.md 產品原則：ommd 與 Claude Code 行為不一致時一律以 Claude Code 為目標。

**派發：** `rel-swe-b231734ff-1`（成本計算統一）。

**驗收：** 重跑 `bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-081-ext.sh <沙盒> ommd`，預期 X2 PASS。

交接單路徑：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-081-ext-verify-fail.md`

---

#### 2. D-181（PASS→FAIL，/resume 選單 session 名稱不顯示含控制字元的首則訊息）

**現象：** test 10 `/resume` 選單，session 首則訊息 `Qa1x\x1b]0;D181\x07Qa2y`，Qa1x 不出現在選單中，raw 輸出為空（`位元組=''`）。

**代碼檢查：** `session_helpers.rs`、`session_switch.rs`、`prompt_text.rs`、`cli_session_store.rs` 在 c7a5cfcb0..b231734ff 區間內**無任何變更**。`pick_session_interactive()`（session_helpers.rs:231）若 `rec.name` 為空則呼叫 `first_user_summary()`（session_helpers.rs:69-80）讀取首則 User 訊息，經 `prompt_line` → `visible()` 將控制字元轉為可見寫法（`\x1b`、`\x07` 等），理論上應顯示 `Qa1x\x1b]0;D181\x07Qa2y`。

**歸屬：** 未能在程式碼變更中鎖定根因，疑為測試環境／時序問題（session `a` 紀錄寫入與 session `b` 讀取之間的競態，或 tmux pipe-pane 捕捉失敗），非可確認的產品程式缺陷。

**裁決：** 交 qa 重複驗收（re-run D-181.sh，觀察是否為間歇性失敗）。若重複且能鎖定程式碼根因，再由 rel-triage 派 rel-swe。

**驗收：** 重跑 `bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-181.sh <沙盒> ommd`，預期 test 10 PASS。

---

#### 3. D-245（PASS→TIMEOUT，K5c ALL_PROXY 無法解析＋HTTP_PROXY 可用時卡住）

**根因：** proxy fallback 邏輯缺陷（PR #772 已合入但修正不完整）。

- `oh-my-moda/crates/oh-my-moda-model/src/tls/proxy_guard.rs:157-169` `choose()`：當 ALL_PROXY 語法合法（`parse()` 只檢查 URL 語法，不做 DNS 解析）但主機無法解析時，`choose()` 回傳 `Choice::Use(ALL_PROXY_url)`。
- `oh-my-moda/crates/oh-my-moda-model/src/tls/proxy_guard.rs:109-125` `apply_with()`：當 `reqwest_reads_all()` 為 true（ALL_PROXY 語法合法），提前 return，不手動設定 proxy，由 reqwest 自行從環境變數讀取。reqwest 則會嘗試用 ALL_PROXY 處理所有請求，但主機 `nohost-d245.invalid` 無法解析，導致請求卡住於 DNS 解析，不會 fallback 到 HTTP_PROXY。

K5c 設定 `ALL_PROXY=http://u245:pw245@nohost-d245.invalid:3128 HTTP_PROXY=$PX`，預期行為：HTTP 請求應使用 HTTP_PROXY；實際：reqwest 嘗試用 ALL_PROXY，卡住於 DNS 解析，超時。

引入該缺陷的程式碼在 c7a5cfcb0 之前即已存在（PR #772 修正不完整），但 baseline 測試碰巧 PASS；b231734ff 重跑時 K5c 持續超時。

**歸屬：** 產品缺陷（implementation defect）。

**裁決：** 修正 `choose()` / `apply_with()` 邏輯：當 ALL_PROXY 主機無法解析時，應 fall back 到 HTTP_PROXY/HTTPS_PROXY（依 FR-327-07 優先序），不應卡住或改為直接連線。參考現有 `handoff/D-245-verify-fail.md` 的修正要求（不重試、錯誤訊息含變數名與正確格式、不含帳號密碼）。

**派發：** `rel-swe-b231734ff-2`（proxy fallback 修正）。

**驗收：** 重跑 `bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-245.sh <沙盒> ommd`，預期 K5c PASS（P5、P6、P6n、V、K5、K5b、K5c 均 PASS）。

交接單路徑：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-245-verify-fail.md`（已存在，供 rel-swe 參考）。

---

### 派發與登錄

**產品缺陷（派 rel-swe，REL_CAP=2 已用滿）：**

1. **D-081-ext** → `rel-swe-b231734ff-1`（成本計算統一，`run_cost_usd` vs `estimated_cost_usd` DATA_RESIDENCY_FACTOR 差異）
2. **D-245** → `rel-swe-b231734ff-2`（proxy fallback，ALL_PROXY 無法解析時不應卡住）

D-181 暫不派 rel-swe，待 qa 重複驗收後再決定。

**缺陷登錄（rel-pm，同步登錄，不等 PM）：**

- D-081-ext：stream-json result.total_cost_usd 與 ommd usage Estimated cost 不一致（×DATA_RESIDENCY_FACTOR=1.1 差異），擋部署
- D-245：ALL_PROXY 主機無法解析時，HTTP 請求卡住不 fallback 到 HTTP_PROXY，擋部署

由 rel-pm 依 `herdr agent prompt wD:pW "請登錄 defect：<ID 建議>、<一句問題>、優先度最高（擋部署），依據 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-b231734ff-triage.md"` 登錄。

**驗收方式：** rel-swe 修正後，由 qa 重跑對應驗收腳本；D-081-ext 預期 X2 PASS，D-245 預期 K5c PASS。

**相關交接單絕對路徑：**
- 此 triage：`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-b231734ff-triage.md`
- D-081-ext verify-fail：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-081-ext-verify-fail.md`（見下文）
- D-245 verify-fail：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-245-verify-fail.md`（已存在）

---

### D-081-ext verify-fail（新建）

**Task ID:** D-081-ext
**來源：** 驗收實測 D-081-ext（qa 2026-12-30，REGRESS-b231734ff 報告）；根因見本 triage Reply 第 1 條。
**失敗項目：** AC-081-03 X2：`-p --output-format stream-json` 的 `result.total_cost_usd=0.009` 與 ommd usage `Estimated cost $0.0099` 不一致（差異 = ×1.1）。

**原因：** `run_cost_usd`（`run_cost.rs:43-51`）不乘 `DATA_RESIDENCY_FACTOR`；`estimated_cost_usd`（`price_table.rs:132-134`）乘 1.1。兩條路徑對同一組 token 給出不同數字。

**修正要求：**
- 統一兩條成本計算路徑，由 lead/pm 裁決方向（`run_cost_usd` 補 1.1 或 `estimated_cost_usd` 去掉 1.1），並同步更新註解契約。
- 不得改變 X1（兩輪互動）的已 PASS 行為。
- 不得改變 X3（快照時限）的僅記錄不判定行為。

**驗證（必做，貼實跑輸出）：**
1. `cargo check --workspace --tests` 通過。
2. 交 qa 重跑 `tests/acceptance/D-081-ext.sh`：X1 PASS、X2 PASS。
3. `cargo test --workspace --no-fail-fast` 通過，貼 test result 行。

**分類：** 實作缺陷

---

### 後續

rel-swe 派發由推進器依 `swe-fix-start.sh <TaskID> --rel` 執行（TaskID 為 D-081-ext、D-245，帶 `--rel` 走出版線名額 REL_CAP）。rel-pm 登錄 defect 後，rel-triage 視為本單處理完畢。
