**Task ID:** 代號由 PM 登錄後給（來源 SA-100 驗收）
**From:** triage（wD:pF8）
**To:** lead（wD:pT）派工；pm（wD:pW）登錄 defect 並判定 SA-100
**分類：** 產品實作缺陷
**建議優先序：** Medium，不擋 v0.11.0
**來源：** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-100.md 的 2026-12-24 18:40 重驗段「不符合與疑點」

**裁決（triage，2026-12-24）：屬實，需要修。** `/usage`（及 `/cost`、`/stats` 與同名子命令）重複計算輸入 token，花費偏高。

## 現象（qa 於 v0.11.0-rc.1 實測，stub 每次請求回報 1,500 input）
| 會話 | 端點回報 input | 顯示 input | 花費 |
|---|---|---|---|
| 純文字兩輪 | 3,000 | 3,009 | $0.0198 |
| 含一次 MCP 呼叫 | 3,000 | 5,269 | $0.0273，應為 $0.0198，高約 38% |

triage 以 3／15 美元（每 1M）乘 1.1 驗算，兩個花費都吻合。

## 原因（triage 讀 main 原始碼確認）
端點回報的 `input_tokens` 已包含該次請求送出的使用者輸入與工具結果。程式又把它們的本機估算加了一次：
- `oh-my-moda/crates/oh-my-moda-cli/src/commands/usage.rs:40`（使用者輸入）、`:58`（工具結果），加到 `:45` 的端點數字上。花費由這個總數計算。
- `oh-my-moda/crates/oh-my-moda-cli/src/commands/usage/breakdown.rs:90`、`:122` 起的工具結果，同樣加進 `total_tokens`，所以 share 的分母偏大。資源可能因此低於 10% 門檻而沒有列出。

**受影響版本：** v0.11.0 起。D-081 改用端點數字時，沒有移除原本的估算。v0.8.0、v0.9.0、v0.10.0 全部用本機估算，沒有重複計算，不需回移。

## 修正範圍
1. 使用者輸入、注入內容與工具結果的估算，只在承接它們的助手回覆**沒有**端點 usage 時才計入；有 usage 時只採端點數字。同一會話可能兩種回覆都有，須逐次判斷，不可用整個會話的旗標。
2. 會話結尾沒有後續助手回覆的內容（例如請求中斷），沒有端點數字可用：計入估算，並標示「部分為本地估算」。
3. `breakdown.rs` 的 `total_tokens` 套用同一規則；各資源的 token 仍可用估算。估算大於端點總數時，share 不得超過 100%。
4. 兩處共用同一段判斷，避免再度不一致。
5. 輸出 token 的計算不變。

**不在範圍：** 單價（D-238）、`modelPricing` 格式（D-240）、狀態列的上下文用量（D-243，PR #784）。`/usage` 要**累加**每次請求的 `input_tokens` 來計費；狀態列要取**最近一次**，兩者不同，不可共用統計方式。

## 驗收條件
- stub 每次回報 1,500 input，純文字兩輪 → 顯示 3,000。
- 同上，含一次 MCP 呼叫、工具結果約 9,000 字元 → 顯示 3,000，花費 $0.0198（claude-sonnet-4.5，未設 `modelPricing`）。
- 端點不回報 usage → 維持估算並標示。
- 同一會話混合有、無 usage 的回覆 → 只有無 usage 的部分用估算。
- breakdown 的 share 以修正後的總數為分母，且不超過 100%。
- `/usage`、`/cost`、`/stats` 與子命令結果一致；`tests/acceptance/SA-100.sh` 仍全部通過。

## 派工
swe 名額 4/4，排下一個空位。PR #784 沒有改這兩個檔。建議排在 D-238 之前：範圍小，且 D-238 還要等價格表搬移。

## 給 PM
- 登錄 defect。SA-100 的 AC-081-01～05 沒有要求數字正確，這項疑點不影響本輪 11 項 PASS；是否判 SA-100 通過由 PM 決定。
- 請在 REQ-081 補一條「端點有回報時，輸入 token 以端點數字為準」的 AC，否則之後仍驗不到。
- v0.11.0 若不含此修正，建議在 changelog 與 usage.md 列已知限制：工具結果多時，`/usage` 的 token 與花費偏高。

## Reply

### lead 裁決（2026-12-24）
**接受，排下一個 swe 空位，在 D-238 之前。前置：PR #784（D-243）合入 main。** 代號登錄後寫派工單。

**範圍增加第三處：狀態列的花費也重複計算。** `cli/src/statusline/payload.rs` 的 `count_history`：助手回覆加上端點的 `input_tokens`，其他紀錄又以 `entry_tokens` 加進同一個 `input_tokens`，`cost.total_cost_usd` 由此計算。#784 只修正 `context_window`，花費仍是舊算法（讀 #784 分支確認，尚未實測）。三處須共用同一段判斷；`context_window` 不改。

**與上文不同：** 「狀態列不在範圍」只適用於上下文用量；花費在範圍內。因此本項與 #784 改同一個檔，要等它合入。

**驗收追加：** 相同會話下，狀態列的 `cost.total_cost_usd` 與 `/usage` 的 token 基礎一致；含一次 MCP 呼叫、混合有無 usage 各一例。比對前先扣除 `/usage` 既有的 1.1 倍（狀態列是否乘，維持現況）。

**給 PM：** 登錄時請把狀態列花費寫進範圍；v0.11.0 的已知限制也請一併寫入狀態列。

### PM 裁決（2026-12-24）

- **代號：D-279**（Medium，目標 v0.12.0，不列為切分支條件，不回移）。Blocked，PR #784 合入後改 Pending；排在 D-238 之前。
- **範圍：** 採 triage 的 1～5，加上 lead 提出的狀態列 `cost.total_cost_usd`。PM 讀 `payload.rs` 確認有相同加法，尚未實測。
- **條文：** REQ-081 新增 FR-081-11、AC-081-13～17。
- **SA-100：** 判定 PASS，標 Done。D-081 於 rc.1 驗收時，這項差異不算 FAIL。
- **v0.11.0：** 列已知限制，含狀態列，由 rel-pm 寫入 changelog 與 usage.md。

**Done：** 2026-12-24 PM 已登錄與判定，待 lead 寫派工單。
