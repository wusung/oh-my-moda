# REQ-397：多供應商的管控與計價

**狀態：** 已採用（PM 2026-12-31）。**任務：** SA-371（SA-368 第 3 批）。OQ-1～5 全部照建議。
**前置：** REQ-323 1b（自訂供應商實際可用）、D-240（`modelPricing`，已合入）。
**來源（2026-12-31 讀取）：**
- https://code.claude.com/docs/en/settings-reference.md （`availableModels`、`availableModelsMatch`、`deniedModels`、`enforceAvailableModels`、`modelPricing`）
- https://code.claude.com/docs/en/model-config.md 「Restrict model selection」
- https://opencode.ai/config.json （`provider.<id>.models.<model>.cost` 的結構）
- ommd 原始碼：`model_policy.rs`、`price_table.rs`、`run_cost.rs`、`model_pricing/parse.rs`、`settings/provider/definition.rs`

**相關：** REQ-175（模型允許清單）、REQ-081（`modelPricing`）、REQ-323（FR-323-03、24、26、27）、REQ-325（型錄價格）、REQ-034（`--max-budget-usd`）。

# 功能描述
1. 管理者可用 `<供應商>/*` 一次允許或封鎖某供應商的全部模型。
2. 使用者可替自訂供應商的模型填價格，讓 `/usage` 與預算上限有意義。組織的價格仍優先。

# 對照 Claude Code
- `availableModels` 的條目是家族、版本前綴或完整 ID。文件**未查到** `*` 萬用字元。`<供應商>/*` 是 ommd 自訂（CC 沒有多供應商）。
- `deniedModels`："**Scope**: Managed. Claude Code ignores the key in user, project, and local settings and in `--settings`, with a warning"。
- 家族條目遇到同家族的指名條目時失效："an entry naming a specific model in a family … disables that family's wildcard entry"。
- `modelPricing`：只讀 managed；`multiplier` "Scales every cost Claude Code computes"；CC 沒有使用者層的價格設定。使用者價格是 ommd 自訂，格式沿用 OpenCode。

# 現況（main，2026-12-31）
- `is_allowed_custom`：`availableModels` 只看含 `/` 的條目，以完整名稱比對；`acme/*` 不符任何模型。
- `first_available` 回傳清單第一條，不分是不是模型名稱。
- `effective_price`：自訂供應商模型只認 `modelPricing` 的 `overrides`，或舊格式以完整名稱寫的絕對費率；否則為未計價。
- `ProviderModel` 沒有價格欄位。

# 功能需求（FR）

## 管控
- **FR-397-01 `<供應商>/*`：** `availableModels` 與 `deniedModels` 接受 `<id>/*`，符合該供應商的全部模型，包括名稱中還有 `/` 的（`openrouter/anthropic/x`）。`availableModelsMatch` 兩種模式結果相同。`moda/*` 符合全部 moda 模型。
- **FR-397-02 只認這一種寫法：** `*`、`*/m`、`acme/gpt*`、`acme/sub/*` 不展開，啟動時各警告一次（含條目與來源檔）。在 `deniedModels` 中的警告寫明「這一條沒有封鎖任何模型」。
- **FR-397-03 指名條目收窄：** 同一份生效清單同時有 `acme/*` 與 `acme/m1` 時，`acme` 只允許指名的條目（照 CC 家族條目的規則）。只影響該供應商。`moda` 的裸名條目（含家族別名）等同 `moda/…` 指名條目，同樣收窄 `moda/*`（PM 2027-01-01）。
- **FR-397-04 拒絕優先與層級：** `deniedModels` 優先於 `availableModels`，仍只讀 managed。managed 定義了 `availableModels` 時，其他層的條目（含 `acme/*`）不生效。沿用 REQ-175 現行規則。
- **FR-397-05 適用位置：** REQ-175 的每一個選模型位置與 `--list-models`、`/model` 清單。以別名展開後的完整 `provider/model` 判定。
- **FR-397-06 Default 改道：** `enforceAvailableModels` 改道時跳過 `…/*` 條目，不得把它當模型名稱。沒有可用的指名條目且目前模型不允許時，啟動失敗，訊息說明需要一個指名條目。不為展開萬用字元而查詢 `/models`。

## 使用者價格
- **FR-397-07 欄位：** `providers.<id>.models.<model>.cost`：`input`、`output`（必填），`cache_read`、`cache_write`（選填）。單位為每 1M tokens 的美元，0～10000。`cache_write` 同時用於 5 分鐘與 1 小時寫入。沒寫的快取單價以 `input` 計。
- **FR-397-08 可用的層：** 只隨供應商定義，來自使用者層、`--settings`、managed（FR-323-03、04）。專案層與 local 層不能提供價格。`moda` 不接受。
- **FR-397-09 無效值：** 缺 `input` 或 `output`、型別錯誤、超出範圍時，只捨棄這個 `cost`，供應商與模型照常可用；警告含鍵的路徑，不含值。`context_over_200k` 與其他鍵忽略並警告。
- **FR-397-10 優先序：**
  1. managed `modelPricing` 中這個完整名稱的列（`overrides`，或舊格式的絕對費率）。
  2. 使用者的 `cost`。
  3. 型錄價格（REQ-325 FR-325-16）。
  4. 未計價（FR-323-24：`-p` 與預算用預設價，`costBasis` 為 `unknown`）。
- **FR-397-11 `multiplier`：** Claude Code 格式的 `multiplier` 套在第 1（`overrides`）～3 項的結果上。第 4 項不套（REQ-081 已定案）。舊格式中以完整名稱寫的倍率也套在第 2、3 項上。
- **FR-397-12 標示：** 用到使用者價格時，`costBasis` 為 `list`，`/usage` 標示「含使用者設定的價格，僅供估算」。套了 managed 的列或倍率時為 `managed`。價格明確寫 0 時以 0 計，不是未計價。
- **FR-397-13 一致：** `/usage`、狀態列、`-p` 的 `total_cost_usd` 與 `--max-budget-usd` 用同一個函式。子代理與輔助請求依各自的模型計價。

# 非功能需求
- NFR-397-01：沒有自訂供應商時，行為與輸出完全不變。
- NFR-397-02：判定與計價不發網路請求。

# 驗收條件（AC）
環境：隔離 HOME、本機 stub 供應商 `acme`、`beta`，每次回應固定 input 1,000,000、output 1,000,000。

| AC | FR | 內容（含對照） |
|---|---|---|
| 397-01 | 01 | `availableModels: ["acme/*"]` → `acme/m1`、`acme/a/b` 可用；`beta/m1` 與 moda 模型被拒。對照：拿掉該條目後 `beta/m1` 可用 |
| 397-02 | 01、04 | managed `deniedModels: ["acme/*"]` → `acme/m1` 被拒、`beta/m1` 可用。同一值寫在使用者層 → 有警告，`acme/m1` 可用 |
| 397-03 | 02 | `deniedModels: ["acme/gpt*"]` → 警告一次，`acme/gpt-x` 可用 |
| 397-04 | 03 | `["acme/*","acme/m1"]` → `acme/m2` 被拒。對照：只有 `acme/*` → 可用 |
| 397-05 | 05 | `["acme/*"]`：`--list-models` 只列 `acme/`；子代理 `model: beta/m1` 依 REQ-175 改用允許的模型，stub `beta` 請求數 0 |
| 397-06 | 06 | `["acme/*","beta/m1"]`、`enforceAvailableModels`、預設模型為 moda → 改道到 `beta/m1`。只有 `["acme/*"]` → 結束碼 1，訊息提到指名條目 |
| 397-07 | 07、12 | `cost {input:2, output:12}` → `-p` 的 `total_cost_usd` 為 14、`costBasis` `list`。`{input:0,output:0}` → 0。拿掉 `cost` → `unknown`、24 |
| 397-08 | 10 | 同上再加 managed `overrides` `acme/m1`（input 1、output 1）→ 2、`managed` |
| 397-09 | 11 | `cost` 2／12 加 managed `multiplier: 0.5` → 7、`managed`。沒有 `cost` 加同一 `multiplier` → 24、`unknown` |
| 397-10 | 08 | 專案層定義 `providers.acme…cost` 為 0 → 整筆忽略並警告，金額不變 |
| 397-11 | 09 | `cost {input:-1, output:12}` → 警告含鍵路徑，請求照送到 `acme`，`costBasis` `unknown` |
| 397-12 | 13 | 價格 2／12、`--max-budget-usd 10`、stub 要求工具呼叫 → 第一次回應後因超過預算停止。對照：`--max-budget-usd 20` → 繼續 |

# 開放問題（待 PM 裁決，附建議）

| OQ | 問題 | 建議答案 |
|---|---|---|
| OQ-1 | 要不要支援 `acme/sub/*`（如 `openrouter/anthropic/*`） | 本項不做。任務只要求供應商層級 |
| OQ-2 | 指名條目是否收窄 `acme/*` | **收窄**（照 CC 家族條目）；合併多層清單時結果較嚴 |
| OQ-3 | 沒寫的快取單價以 `input` 計，或照 OpenCode 以 0 計 | **以 `input` 計**：寧可高估，預算上限才有意義。OpenCode 的預設值未查證 |
| OQ-4 | 分級價格 `context_over_200k` | 本項不做，隨 REQ-325 的型錄分級一起 |
| OQ-5 | managed 只設 `multiplier` 時，使用者可用低價讓 `--max-budget-usd` 失效，算不算放寬 | 不算：預算上限是使用者自己給的旗標，沒有 managed 的預算設定。組織要固定單價時寫 `overrides` |

# 建議分批
1. 管控（FR-01～06）。2. 價格（FR-07～13）。兩批不與 D-238、D-240 系列的計價修改同時派。

# 變更紀錄
- 2026-12-31：初版（SA-371）。CC 行為依文件，本項未做實測（新增部分都是 ommd 自訂）。
