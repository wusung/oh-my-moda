# REQ-326：自訂供應商的 Anthropic Messages 協定

**狀態：** PM 已採用（2026-12-24），OQ-1～OQ-3 全部裁決。**任務：** SA-370。**前置：** REQ-323 第 2 批（Responses）合入。
**來源：** 使用者 2026-12-24 指示完整參考 OpenCode；SA-368 對照第 2 批。
**依據（2026-12-24 查閱，沒有實測）：** Anthropic API 概觀 https://platform.claude.com/docs/en/api/overview.md 、版本 https://platform.claude.com/docs/en/api/versioning.md 、模型清單 https://platform.claude.com/docs/en/api/models/list.md 、自適應思考 https://platform.claude.com/docs/en/build-with-claude/thinking/adaptive.md 、固定預算思考 https://platform.claude.com/docs/en/build-with-claude/extended-thinking.md 、effort https://platform.claude.com/docs/en/build-with-claude/effort.md 、快取 https://platform.claude.com/docs/en/build-with-claude/prompt-caching.md ；MiniMax https://platform.minimax.io/docs/api-reference/text-anthropic-api.md ；DeepSeek https://api-docs.deepseek.com/guides/anthropic_api ；Thinking Machines https://tinker-docs.thinkingmachines.ai/tinker/compatible-apis/anthropic/ 。
**相關：** REQ-323（自訂供應商）、REQ-325（型錄）、REQ-179（effort）、REQ-184（舊名變數）。

# 功能描述
自訂供應商可以使用 Anthropic Messages 協定，並可在模型層指定協定。這樣能使用 Anthropic API key、MiniMax 等供應商，以及同時提供多種協定的閘道。

CC 可用 `ANTHROPIC_BASE_URL` 換掉整個端點，但不能同時使用多個供應商。本 REQ 屬 ommd 自訂，理由同 REQ-323。

# 使用者故事
- 我有 Anthropic API key，想在 moda 之外直接使用 Claude 模型。
- 我的閘道以 Anthropic 協定提供 Claude，以 Chat Completions 提供其他模型，想用同一個供應商設定。

# 現況（讀碼，2026-12-24）
`oh-my-moda-model/src/anthropic.rs` 是 moda 主對話的用戶端，串流、重試與工具轉換都可沿用。直接用於其他供應商有下列問題：

| 項目 | 現況 | 須處理 |
|---|---|---|
| 網址 | 沒有 `/v1` 時自動補上 | 自訂供應商不得自動補（FR-323-01） |
| 金鑰 | 沒有金鑰時讀 `OMMD_*`、`ANTHROPIC_*`、`MODA_API_KEY` | 不得使用（FR-323-12） |
| thinking | 只送 `type: "enabled"` 與 `budget_tokens` | Claude 4.7 以後的模型會回 400，須改送 `adaptive` |
| effort | 本檔沒有送出 `output_config` | 須新增 |
| 快取 | 不送 `cache_control` | 直接使用 Anthropic 時，每回合都以全價計算輸入 |
| 模型清單 | 只讀第一頁 | Anthropic 會分頁，須依 `has_more` 續讀 |

# 功能需求

## 一、設定
- **FR-326-01 協定：** `api` 新增值 `anthropic-messages`。請求送到 `{baseURL}/messages`，清單為 `{baseURL}/models`，不自動補 `/v1`。
  - `baseURL` 主機為 `api.anthropic.com` 且沒寫 `api` 時，預設為此協定。其他主機的預設依 FR-323-32。
  - 不自動改用其他協定重試。
- **FR-326-02 模型層的協定與網址：** `models.<model>` 可寫 `api` 與 `baseURL`，優先於供應商層。適用全部三種協定。

```json
{
  "providers": {
    "acme": {
      "baseURL": "https://gateway.example.com/v1",
      "env": ["ACME_KEY"],
      "models": {
        "claude-opus-5-6": { "api": "anthropic-messages", "baseURL": "https://gateway.example.com/anthropic/v1" }
      }
    }
  }
}
```

  - 模型層 `baseURL` 的協定、主機與連接埠必須和供應商層相同，只有路徑可以不同；不同時該模型不可用並說明原因，供應商的其他模型不受影響。理由是同一把金鑰不得因模型而送往另一個主機。
  - 模型清單一律從供應商層的 `baseURL` 查詢。清單中有、但 `models` 沒寫的名稱，使用供應商層的協定。
- **FR-326-03 認證標頭：** 預設送 `x-api-key`。`compatibility.apiKeyHeader` 可設為 `x-api-key` 或 `bearer`；設為 `bearer` 時送 `Authorization: Bearer`。只送其中一個。
  - 只用於此協定；用在其他協定時忽略並警告。
  - 理由：Anthropic 與 DeepSeek 兩種都接受，MiniMax 文件的範例使用 Bearer，OpenCode 對相容端點使用 `x-api-key`。
- **FR-326-04 固定標頭：** 送 `anthropic-version: 2023-06-01`。
  - 較新的 `2026-10-21` 只改變 ommd 沒有使用的欄位，而相容端點未必認得。
  - 不送 `anthropic-beta`。使用者須要時可寫在 `headers`，例如 `anthropic-beta`、`anthropic-workspace-id`。
  - `headers` 在此協定另外禁止 `x-api-key` 與 `anthropic-version`，處理方式同 FR-323-40。

## 二、請求與回應
- **FR-326-05 沿用：** 系統提示、訊息、工具、`tool_result`（含 `is_error`）、圖片、串流事件、停止原因、重試與錯誤處理沿用現有 Anthropic 路徑。FR-323-15～18、21～25、40、41 適用。只送 `messages`、`system`、`tools`、`max_tokens`、`stream` 與本節列出的欄位，不送使用者或帳號識別資料。
- **FR-326-06 輸出上限：** `max_tokens` 為必填，依序為：使用者明確設定 → `limit.output` → 模型清單的 `max_tokens` → 32000。最後一項在已知上下文長度時改用 `min(32000, 上下文／2)`（PM 2026-12-31：固定 32000 會讓小上下文模型每次被拒）。
- **FR-326-07 上下文：** `limit.context` → 模型清單的 `max_input_tokens` → 現行假設值並警告一次。清單的值為 0 或 `null` 時視為沒有。
- **FR-326-08 thinking：** 使用者開啟 thinking，且 `capabilities.reasoning.supported` 為 `true` 時才送。形式由 `capabilities.reasoning.type` 決定：

| `type` | 送出 |
|---|---|
| `adaptive`（預設） | `{"type": "adaptive"}`，不送 `budget_tokens` |
| `budget` | `{"type": "enabled", "budget_tokens": N}`，沿用現有的上下限調整 |

  - 使用 `adaptive` 而使用者設了 `MAX_THINKING_TOKENS` 等預算時，說明一次預算不適用。
  - `compatibility.thinkingDisplay` 為 `true` 時，`adaptive` 另送 `display: "summarized"`。主機為 `api.anthropic.com` 時預設 `true`，否則預設 `false`。Anthropic 預設不回傳思考文字，沒有此欄位時畫面看不到內容。
- **FR-326-09 thinking 的回送：** `thinking`（含 `signature`）與 `redacted_thinking` 區塊原樣送回，只送給產生它的同一供應商與同一模型。換模型、換供應商或壓縮後不送。沒有 `signature` 的區塊不送回。
  - **400 復原（PM 2026-12-31）：** 回應為 HTTP 400、錯誤全文含 `The block is bound to a different conversation`，且該次請求含回送的 thinking 區塊 → 去掉此前的區塊重送一次，使用者不看到錯誤；之後新產生的區塊照常回送。其他 400 不重送。第 1 批即包含回送與復原。
- **FR-326-10 effort（PM 2026-12-31：延到 SA-179 有 effort 設定入口時實作，AC-326-12 一併延後）：** `capabilities.reasoning.effort` 包含所選等級時送 `output_config.effort`，否則不送並說明（FR-323-25）。
- **FR-326-11 快取：** `compatibility.cacheControl` 為 `true` 時，在請求最上層送一個 `cache_control: {"type": "ephemeral"}`，由 Anthropic 自動決定快取位置。
  - 主機為 `api.anthropic.com` 時預設 `true`，其他預設 `false`，因為相容端點可能忽略或拒絕這個欄位。
  - 使用 5 分鐘的預設時限。
- **FR-326-12 用量：** `input_tokens`、`cache_read_input_tokens`、`cache_creation_input_tokens`（含 5 分鐘、1 小時細分）分別計入，三者不重疊，不得相減。
- **FR-326-13 模型清單：** 依 `has_more` 與 `last_id`（`after_id`）讀完全部頁面，最多 20 頁。回應沒有這些欄位時視為單頁。沿用 FR-323-10、11 的驗證與列出規則。
- **FR-326-14 工具名稱與 id：** 長度與字元限制沿用現有 Anthropic 路徑。其他協定產生的工具 id 依 FR-323-23 轉換。

## 三、型錄
- **FR-326-15：** REQ-325 的快照重新產生，加入此協定的供應商與模型：
  - 供應商：`anthropic`、`minimax`、`minimax-cn`、`minimax-coding-plan`、`minimax-cn-coding-plan`、`freemodel`、`rayline`、`subconscious`、`thinkingmachines`；
  - 其他供應商中標示為此協定的模型，寫入模型層的 `api` 與 `baseURL`。
  - 型錄的 `reasoning_options` 含 `budget_tokens` 時，`capabilities.reasoning.type` 為 `budget`，否則為 `adaptive`。
  - 主機與供應商不同的模型依 FR-325-03 不列入，例如 `thinkingmachines` 有 8 個模型使用另一個主機。
- **FR-326-16 說明文件：** `docs/usage.md` 加入 Anthropic API key 與混合協定閘道的範例，並寫明不支援以 Claude 訂閱登入、相容端點未實測。

# 非功能需求
- NFR-326-01：沒有使用此協定的供應商時，送往 moda 的請求逐位元不變，包括 thinking 的形式。
- NFR-326-02：與 moda 共用的部分抽出後共用；供應商差異以供應商定義表示，不在 `anthropic.rs` 內判斷供應商 id。
- NFR-326-03：NFR-323-01 適用於 `x-api-key`。

# 驗收標準
隔離 HOME、假金鑰、本機 stub。`api.anthropic.com` 的預設值以單元測試驗證，不連線。

| AC | 對應 | 步驟與預期 |
|---|---|---|
| 01 | 01 | `acme` 設 `api: "anthropic-messages"`，`baseURL` 為 `http://127.0.0.1:<port>/x` → 只請求 `/x/messages`；端點回 404 → 報錯，沒有改打其他路徑 |
| 02 | 02 | 同一供應商的 `m1` 用 Chat Completions、`m2` 在模型層寫 Anthropic 協定與另一路徑 → 分別送到正確路徑與格式；同一會話來回切換，工具呼叫與結果配對正確 |
| 03 | 02 | `m2` 的 `baseURL` 改為另一個連接埠的 stub → `m2` 不可用並說明，該 stub 收到 0 個請求，`m1` 正常 |
| 04 | 03、04 | 預設 → 有 `x-api-key`，沒有 `Authorization`。`apiKeyHeader: "bearer"` → 相反。兩者都有 `anthropic-version: 2023-06-01` 與 REQ-323 的 `User-Agent`，沒有 `anthropic-beta` |
| 05 | 04 | `headers` 設 `anthropic-beta` → 送出。設 `X-Api-Key` 或 `anthropic-version` → 該供應商停用，訊息不含值 |
| 06 | 05 | 設定 `OMMD_API_KEY`、`ANTHROPIC_API_KEY`、`MODA_API_KEY` 為不同假值，`acme` 沒有金鑰 → acme 收到的請求不含任何一個值 |
| 07 | 05 | 串流回傳兩個工具呼叫，其中一個工具失敗 → 兩個都執行；下一個請求的 `tool_result` 配對正確，失敗者有 `is_error: true` |
| 08 | 06、07、13 | 清單分兩頁，`m9` 在第二頁，`max_input_tokens` 為 200000、`max_tokens` 為 8000 → `m9` 可選用，`max_tokens` 為 8000，上下文為 200000。寫 `limit` → 以 `limit` 為準。值為 0 → 使用 32000 與假設值 |
| 09 | 08 | 開啟 thinking：`adaptive` → 沒有 `budget_tokens`，設預算時說明一次；`budget` → 有 `budget_tokens`；`supported` 未設 → 沒有 `thinking` 欄位 |
| 10 | 08、11 | 單元測試：`api.anthropic.com` 的請求有 `display: "summarized"` 與最上層 `cache_control`；其他主機兩者都沒有；以 `compatibility` 明確設定時照設定 |
| 11 | 09 | 回應含 `thinking`、`redacted_thinking` 與工具呼叫 → 下一個請求原樣含兩者。換模型、換供應商、壓縮後 → 不含。以 `--resume` 恢復並使用原模型 → 仍含 |
| 12 | 10 | `effort` 清單含 `high`，`--effort high` → `output_config.effort` 為 `high`；選清單外的等級 → 不送並說明一次 |
| 13 | 12 | `input_tokens` 100、`cache_read_input_tokens` 900、`cache_creation_input_tokens` 50 → 三項分別為 100、900、50 |
| 14 | 15 | 重新產生快照 → 含 `anthropic` 等 9 個供應商；混合協定供應商的模型有正確的 `api`；沒有主機不同的模型 |
| 15 | NFR-01 | 使用 moda 時，對話、thinking、工具各一輪的請求內容與標頭跟修改前逐位元相同 |
| 16 | 16 | `docs/usage.md` 的範例以 stub 實跑可用，並含 FR-326-16 的說明 |

**實機驗收：** 需要 Anthropic API 額度，由 PM 上報。沒有額度時標為未實測，不擋合入。

# 裁決紀錄
**PM 2026-12-24：** OQ-1、OQ-2 照建議採用。OQ-3 另立 SA-375 查證。

| OQ | 項目 | 說明與建議 |
|---|---|---|
| OQ-1 | 直接使用 Anthropic 時預設啟用快取 | 快取寫入為輸入單價的 1.25 倍，之後讀取遠低於全價，多回合的代理會明顯省錢。**建議：** 採用 FR-326-11，只對 `api.anthropic.com` 預設啟用。 |
| OQ-2 | 模型層 `baseURL` 限制同一主機 | OpenCode 沒有這項限制。型錄中只有少數模型受影響（SA-369 統計為 22 個）。**建議：** 採用，使用者可另外定義一個供應商。 |
| OQ-3 | moda 路徑的 thinking 形式 | moda 若提供 Claude 4.7 以後的模型，現行的 `enabled` 可能被拒絕，這次沒有查證。**建議：** 不在本 REQ 處理，由 PM 決定是否另開查證任務。 |

# 分批建議
| 批 | 內容 | 前置 |
|---|---|---|
| 1 | 協定、認證、清單、用量（FR-326-01、03～07、12～14） | REQ-323 第 2 批 |
| 2 | 模型層協定、thinking、effort、快取（FR-326-02、08～11） | 第 1 批 |
| 3 | 型錄與說明文件（FR-326-15、16） | 第 2 批、REQ-325 第 1 批 |

# 不在範圍
Claude 訂閱登入（條款不明確，SA-365 [C1][C2]）、Workload Identity Federation 與 OAuth 存取權杖、伺服器端工具、Files API、批次 API、`/messages/count_tokens`、Vertex 與 Bedrock 上的 Claude（SA-373）。

# 變更紀錄
- 2026-12-24：初版（SA-370）。
