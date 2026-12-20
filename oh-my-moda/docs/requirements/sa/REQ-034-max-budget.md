# REQ-034：花費上限 `--max-budget-usd <amount>`（`-p` 模式）

**狀態：** PM 已採用（2026-12-20，backlog d5db65cdf；OQ-1＝A；backlog SA-034）

## 功能描述
在 `-p` 模式設定單次執行的預估花費上限（美元）。

- 每次模型回應後，ommd 依回應的 token 用量累計預估花費。累計達上限時停止迴圈，不再執行該回應要求的工具呼叫、不再發出請求。
- 結果以 `subtype: error_max_budget_usd`、`is_error: true` 回報，exit 1。
- 互動模式忽略此旗標。

前提：ommd 先要能算出預估花費。現況 `-p` 的 `total_cost_usd` 固定為 0（見現況），moda 模型的價格來源見 OQ-1。

## 現況（ommd，main bf2c1371e）
- 無 `--max-budget-usd`：`crates/oh-my-moda-cli/src/args.rs` 無此欄位，rc.11 實測 `unexpected argument`（backlog SA-034）。
- `-p` 結果物件的 `total_cost_usd` 寫死 `0.0`：`crates/oh-my-moda-cli/src/commands/default.rs:211`。
  - token 累計只有 `input_tokens`／`output_tokens`（`default.rs:131-135`、`168-176`），而且只在 output-format 非 text 時累計（`default.rs:164`）。
- 價格表只在 `/usage`：`crates/oh-my-moda-cli/src/commands/usage.rs:54` `model_price_table()`。
  - 只列舊 Claude 模型（`claude-opus-4.5` 等），無 moda 模型。
  - 查無價格時該模型不計價（`usage.rs:114` 回 `None`）。
- 已有同型錯誤路徑可比照：`--max-turns` 的 `error_max_turns`（`args.rs:112-118`、`default.rs:229-233`）。

## Claude Code 行為（來源）

### 官方文件（2026-12-20 讀取，逐字引用）
- https://code.claude.com/docs/en/cli-reference `--max-budget-usd`：
  > Stop the run once estimated spend on API calls reaches this amount (print mode only). Claude Code checks the cap against its client-side cost estimate, which can differ from your bill. Spend from subagents counts toward the cap. Spend can pass the cap, so leave headroom. When you return to a conversation with `--continue` or `--resume`, totals restored from earlier runs don't count toward it. Once spend reaches the cap, spawning another subagent fails with `Budget limit reached`, and Claude Code stops background subagents that are still running; the cap-enforcement behaviors require Claude Code v2.1.217 or later
- https://code.claude.com/docs/en/agent-sdk/agent-loop
  - 「Budget headroom」段：
    > Claude Code compares spend with the `max_budget_usd` / `maxBudgetUsd` cap after model responses arrive, because each response's cost comes from the token usage the API returns with it. The response that reaches the cap still completes and counts toward `total_cost_usd`. Spend can therefore pass the cap by up to the cost of that one response, plus anything that subagents still running at that moment spend before they stop.
  - 串流輸入：
    > The budget total keeps accumulating across messages, and once spend reaches `maxBudgetUsd`, later messages in the same conversation end with the `error_max_budget_usd` result. A `/clear` starts the budget over.
  - 結果子型別表：「`error_max_budget_usd` | Hit the `maxBudgetUsd` limit before finishing」。另有：「The `result` field contains the final text output and is only present on the `success` variant.」
- `claude --help`（2.1.353）：「--max-budget-usd <amount>  Maximum dollar amount to spend on API calls (only works with --print)」

### CC 2.1.353 黑箱實測（2026-12-20，SA）

**環境**
- 本機假 Anthropic Messages API（`127.0.0.1:18430`），改寫為回傳可設定的 usage（`OUT_TOK`）。
- 隔離 `CLAUDE_CONFIG_DIR`，假金鑰，預設模型 `claude-opus-5-5`。
- 本環境計價：1 input token ＋ 100,000 output tokens ＝ `total_cost_usd` 2.000004。
- 證據：`/tmp/cc-sa030/out/bud_*`、`/tmp/cc-sa030/out/tty_budget`（暫存，未進 repo）。

| # | 情境 | 結果 |
|---|---|---|
| B1 | `--max-budget-usd 1000`，單次回應 $2 | exit 0，`subtype: success`，`result: "DONE"` |
| B2 | `--max-budget-usd 0.01`，text 輸出，單次回應 $2 | exit 1；**stdout** 為 `Error: Exceeded USD budget (0.01)`（無結尾換行），stderr 空；模型文字 `DONE` 未輸出 |
| B3 | 同 B2，`--output-format json` | exit 1。單一物件，欄位如下 |
| B4 | 同 B2，`--output-format stream-json --verbose` | exit 1，最後一行為與 B3 相同欄位的 `result` |
| B5 | 首次回應即為 `tool_use`（Bash），`--max-budget-usd 0.01`，允許 Bash | 1 個請求後停止；stream 只有 `system`、`assistant`（tool_use）、`result`，**無 tool_result**：該工具呼叫未執行 |
| B6 | 每次回應約 $0.006（300 output tokens），連續 tool_use，`--max-budget-usd 0.01` | 第 1 次 $0.006 未達上限，繼續；第 2 次累計 $0.012008 達上限，停止。`num_turns: 2`，2 個請求 |
| B7 | `--max-budget-usd 0.000001`，回應只有 1 output token | 仍發出 1 個請求（檢查在回應之後），`error_max_budget_usd`，`total_cost_usd: 0.000024`，`errors: ["Reached maximum budget ($0.000001)"]` |
| B8 | 值為 `0`、`-1`、`abc` | exit 1，0 個請求，stderr `error: option '--max-budget-usd <amount>' argument '<v>' is invalid. --max-budget-usd must be a number greater than 0` |
| B9 | stream-json 輸入兩則 user，`--max-budget-usd 0.01`，第 1 則即超支 | 只發 1 個請求；stdout 2 個 `result`，皆 `error_max_budget_usd`（第 2 則未呼叫 API 直接回錯）；exit 1 |
| B10 | `--model some-unknown-model-xyz`（CC 無此模型價格），`--max-budget-usd 0.01` | stderr `[claude-code:unrecognized_model] {"model":"some-unknown-model-xyz","query_source":"sdk"}`；仍以預設價格計價（`costUSD: 2.000004`，`modelUsage.<model>.costBasis: "unknown"`），照常觸發 `error_max_budget_usd` |
| B11 | 互動模式（pty）`claude --max-budget-usd 0.01`，輸入 `go`，模型連續兩次 tool_use，每次 $2 | 無任何提示；3 個請求全部完成（約 $6），**旗標被忽略** |

**B3 json 結果物件的欄位**

| 欄位 | 值 |
|---|---|
| `type` | `"result"` |
| `subtype` | `"error_max_budget_usd"` |
| `is_error` | `true` |
| `errors` | `["Reached maximum budget ($0.01)"]` |
| `terminal_reason` | `"budget_exhausted"` |
| `total_cost_usd` | `2.000004` |
| `num_turns` | `1` |
| `stop_reason` | 該次回應的 stop_reason（`end_turn` 或 `tool_use`） |
| `result` | **無此欄位** |
| `modelUsage.<model>.costUSD` | 有值 |

## 使用者故事
- 作為在 CI 跑 `ommd -p` 的維護者，我設 `--max-budget-usd 2`，模型陷入長迴圈時會自動停下，CI 依 exit 1 與 `error_max_budget_usd` 判斷原因。
- 作為從 Claude Code 搬腳本的使用者，`--max-budget-usd` 旗標與結果格式不變，我的解析程式不必改。

## 功能需求（FR）
- **FR-034-01 旗標與驗證**
  - 新增 `--max-budget-usd <amount>`，接受大於 0 的十進位數。
  - `0`、負數、非數字：exit 1、不發請求，stderr `error: option '--max-budget-usd <amount>' argument '<v>' is invalid. --max-budget-usd must be a number greater than 0`（對標 B8）。
- **FR-034-02 預估花費計算**
  - 每次模型回應後，依回應 usage（input、output、cache read、cache write tokens）與該模型單價累計 `total_cost_usd`。
  - 子 agent 的花費計入同一總額。
  - 價格來源與 moda 模型計價見 OQ-1。
  - 此累計同時用來填 `-p` 結果的 `total_cost_usd`，取代 `default.rs:211` 的固定 0。
- **FR-034-03 檢查時點**
  - 只在模型回應完成後檢查：累計 ≥ 上限即停止。
  - 已收到的回應計入總額，可超過上限（對標 B6、B7）。
  - 停止時不執行該回應要求的工具呼叫，不再發出請求（對標 B5）。
- **FR-034-04 結果輸出**
  - **text**：stdout 印 `Error: Exceeded USD budget (<amount>)`，不印模型文字，exit 1（對標 B2）。`<amount>` 為使用者輸入值的原字串。
  - **json／stream-json**：結果物件 `subtype: "error_max_budget_usd"`、`is_error: true`、`errors: ["Reached maximum budget ($<amount>)"]`，不含 `result` 欄位，含實際 `total_cost_usd`、`num_turns`、`usage`、`session_id`，exit 1（對標 B3、B4）。
  - `terminal_reason: "budget_exhausted"` 是否輸出見 OQ-3。
- **FR-034-05 stream-json 輸入多輪**
  - 總額跨訊息累計。
  - 達上限後，後續每則 user 訊息不呼叫 API，直接輸出一個 `error_max_budget_usd` result（對標 B9）。
  - 依賴 REQ-031。
- **FR-034-06 子 agent**
  - 達上限後新的子 agent 呼叫失敗，tool_result 為 `Budget limit reached`。
  - 仍在執行的背景子 agent 被停止（依文件；本次未實測，見 OQ-4）。
- **FR-034-07 resume**：`--resume`／`--continue` 時，先前執行的花費不計入本次上限（依文件；本次未實測）。
- **FR-034-08 互動模式**：互動模式接受此旗標但不生效，不報錯、不提示（對標 B11）。
- **FR-034-09 未設定**：不限制花費（現行行為）。

## 非功能需求（NFR）
- NFR-034-01：花費計算為本地運算，不額外呼叫任何計價 API。
- NFR-034-02：計價結果為預估值。`--help` 與文件須註明「client-side estimate，可能與實際帳單不同」。

## 驗收條件（AC）
以可設定 usage 的假 API 黑箱測試。單價依 OQ-1 裁決的價格表；下列以「單次回應花費 C」表示，測試時以 token 數調整 C。

- AC-034-01：`ommd -p go --max-budget-usd 1000`，C 遠小於 1000：exit 0，json 結果 `subtype: success`，`total_cost_usd` ＝ C（非 0）。
- AC-034-02：`ommd -p go --max-budget-usd 0.01`，C > 0.01，text 輸出：
  - exit 1；
  - stdout 為 `Error: Exceeded USD budget (0.01)`；
  - 不含模型回覆文字。
- AC-034-03：同 AC-034-02，`--output-format json`，結果物件：
  - `subtype` ＝ `error_max_budget_usd`、`is_error` ＝ true；
  - `errors` ＝ `["Reached maximum budget ($0.01)"]`；
  - 無 `result` 鍵，`total_cost_usd` ＝ C；
  - exit 1。
- AC-034-04：假 API 第一次回應為 Bash tool_use（`touch probe.txt`）且 C > 上限，`--allowedTools Bash`（或等效放行）：
  - 假 API 只收到 1 個請求；
  - `probe.txt` 不存在；
  - stream-json 無 `tool_result`。
- AC-034-05：每次回應 C ＝ 上限 × 0.6，連續 tool_use：第 2 次回應後停止，`num_turns: 2`，假 API 收到 2 個請求，`total_cost_usd` ≈ 上限 × 1.2。
- AC-034-06：`--max-budget-usd 0`、`-1`、`abc`：皆 exit 1、0 個請求，stderr 含 `must be a number greater than 0`。
- AC-034-07：`--input-format stream-json --output-format stream-json --verbose --max-budget-usd 0.01`，stdin 兩則 user，第 1 則 C > 0.01：
  - 假 API 只收到 1 個請求；
  - stdout 2 個 result，皆 `error_max_budget_usd`；
  - exit 1。
  - 依賴 REQ-031。
- AC-034-08：pty 互動模式 `ommd --max-budget-usd 0.01`，輸入 `go`，C > 0.01：正常完成回覆，無預算錯誤。
- AC-034-09：不帶旗標、C 很大：exit 0，`subtype: success`。

## 相依
- REQ-012：`-p` 結果物件與 exit code 規則。
- REQ-031：stream-json 輸入（FR-034-05、AC-034-07）。
- `/usage` 價格表（`commands/usage.rs`）：建議抽成共用模組，見 OQ-2。

## 建議里程碑
開放線（v0.9.0 之後，依 lead 排程；SPRINT-FOCUS 期間不派）。OQ-1 已裁決（A）。

## 優先序與規模
P2／M：
- 旗標與檢查本身是 S。
- 須補 `-p` 的實際計價（所有 output-format 都累計、含 cache tokens、子 agent 計入）與共用價格表，合計 M。

## 依賴關係圖
```mermaid
graph LR
  PRICE[共用模型價格表 OQ-1 OQ-2] --> COST[-p total_cost_usd 實算]
  COST --> R034[REQ-034 max-budget-usd]
  R012[REQ-012 -p 結果物件] --> R034
  R031[REQ-031 stream-json 輸入] --> R034
```

## 開放問題
- **OQ-1（PM）moda 模型的價格來源（moda 平台例外）**
  - CC 以內建 Anthropic 牌價計價；未知模型仍以預設價格計價，`costBasis: "unknown"`（B10）。
  - ommd 主要跑 moda 模型（NIM、moda-opus 等），沒有 CC 牌價可對。
  - 選項：
    - A：moda 端點若有提供單價就用端點價格；沒有則用設定檔 `modelPricing` 覆寫；都沒有時依 CC 以預設價格計價並標 `costBasis: "unknown"`。
    - B：查無單價時視為 0 元，等於預算永不觸發。
    - C：查無單價時拒絕 `--max-budget-usd`（exit 1，說明該模型無價格）。
  - SA 建議 A：與 CC「未知模型仍計價」一致，且讓預算上限在 moda 上有實際作用。
  - 預設價格取哪一級須 PM 決定（建議與 `/usage` 一致）。
- **OQ-2（Lead）價格表位置**
  - `usage.rs:54` 的價格表在 CLI crate 內，只列舊模型。
  - 建議抽到 library（如 `oh-my-moda-config` 或新 `pricing` 模組），`/usage` 與 `-p` 共用，並補 2.1.353 的現行模型名。
- **OQ-3（Lead）結果物件額外欄位**
  - CC 結果另有 `terminal_reason`、`modelUsage`（含 `costUSD`、`costBasis`）等欄位。
  - 建議本 REQ 只要求 FR-034-04 列出的欄位；`terminal_reason: "budget_exhausted"` 一併輸出，成本低且利於對標。其餘欄位依 REQ-012 欄位校準另案處理。
- **OQ-4（Lead）子 agent 與背景子 agent 的預算行為**
  - FR-034-06、FR-034-07 依文件撰寫，本次未以子 agent 實測。
  - 建議實作前由 Lead 以假 API 補測 `Budget limit reached` 文字與背景子 agent 停止時點，再補 AC。

- **PM 裁決（2026-12-20，backlog d5db65cdf）**
  - OQ-1＝A（moda 例外）：價格依序取自 moda 端點的單價 → settings `modelPricing` → 預設價。
    - 用到預設價時，結果標 `costBasis: "unknown"`。
    - 預設價與 `/usage` 一致。
  - OQ-2～4：交 Lead。

## 變更紀錄
- （初版，日期未記）FR-034-01～03、NFR-034-01～02、AC-034-01～02。
  - 錯誤訊息寫 `Budget limit of $<amount> USD exceeded.`，非 CC 文字。
  - 「預估花費超過即立即退出」與 CC「回應後檢查」不符。
- 2026-12-20：依 CC 2.1.353 重核改寫（SA；PM DONE-NOEVID 核對 23f8095e6）。
  - 以黑箱實測 B1～B11 更正錯誤文字（text：`Error: Exceeded USD budget (<amount>)`；json：`error_max_budget_usd`＋`Reached maximum budget ($<amount>)`）、exit 1、檢查時點、值驗證、stream-json 多輪、互動模式忽略。
  - 新增 moda 計價開放問題。
- 2026-12-20：PM 採用（d5db65cdf），OQ-1＝A 寫入。
