# REQ-323：多模型來源（第 1 期：`provider/model` 與自訂 OpenAI 相容端點）

**狀態：** PM 已採用（2026-12-24），含第 2 批（Responses，第八節）；OQ-1～OQ-8 全部裁決。設定格式依 SA-368 的 OpenCode 對照修訂（PM 採用）。**任務：** SA-365。
**來源：** 使用者 2026-12-24 指示（以 Claude Code 的介面使用其他供應商的模型；參考 OpenCode 的模型來源）；OpenCode 文件 https://opencode.ai/docs/providers/ 、https://opencode.ai/docs/models/ （2026-12-24）。
**相關：** REQ-221（登入與憑證）、REQ-292（endpoint 與金鑰的來源檢查）、REQ-013／206（`--model`、`--list-models`）、REQ-174（fallback）、REQ-175（模型允許清單）、REQ-179（effort）、REQ-081（計價）、REQ-287（工具名稱長度）、REQ-321（圖片）。

# 功能描述
使用者可以在設定檔定義其他模型供應商，並以 `provider/model` 選用。第 1 期支援 OpenAI 相容端點，涵蓋 OpenAI API key、閘道（OpenRouter、LiteLLM 等）與本機模型（Ollama、LM Studio、vLLM）。

**與 Claude Code 的關係：** CC 只支援 Claude 模型，沒有對應行為。本 REQ 全部屬 ommd 自訂，理由是使用者指定的產品目標。工具、權限、hooks、會話等其餘行為仍以 CC 為準，不因供應商而改變。

| 期 | 內容 | 狀態 |
|---|---|---|
| 1 | 本文件（1a、1b、2 三批） | 已採用 |
| 2 | ChatGPT 訂閱（REQ-324，SA-366）、GitHub Copilot（SA-367，先做技術評估） | ChatGPT 採用；Copilot 待評估 |
| 3 | Azure Entra ID、Bedrock SigV4、Vertex ADC | 之後另立。Google、xAI、Azure、Bedrock 的 API key 由第 1 期涵蓋；Claude 訂閱、SuperGrok、GitLab Duo、Google AI Ultra 不採用 |

# 使用者故事
- 我有 OpenAI 或 OpenRouter 的 API key，想在 ommd 內直接使用這些模型。
- 我在本機執行 Ollama，想在沒有金鑰、也沒有 moda 帳號的情況下使用 ommd。
- 我開啟別人的 repo 時，不希望它的設定檔把我的金鑰或程式碼送到其他地方。

# 現況（讀碼，2026-12-24，main `b8fb99d19`）
主對話（互動與 `-p`）與 `Agent` 工具的子代理使用 Anthropic Messages 協定。`oh-my-moda-model/src/moda.rs` 另有 `/chat/completions` 用戶端，`remote_control`、`agent-prompt`、`subagent`、`session`、`plugin` 等命令以 `model_access::moda` 建立它。所以目前同一個 moda 端點依命令使用兩種協定。

**該用戶端能否沿用：只能沿用一部分。**

| 項目 | 現況 | 結論 |
|---|---|---|
| 送出、逾時、重試、拒絕重新導向 | 已有，與 Anthropic 路徑共用 | 沿用 |
| 訊息轉換（`system`、`tool_calls`、`tool_call_id`） | 已有 | 沿用，並補下列缺口 |
| 串流 | 固定送 `stream: false`；`stream()` 回「Streaming not implemented」 | 須新做 |
| 串流事件 | 不產生事件。即時回覆、狀態列、中斷時保留的內容與 `stream-json` 都依賴 Anthropic 格式事件 | 須新做 |
| 工具呼叫 | 能解析 `tool_calls`；`arguments` 為空字串或無效 JSON 時整個回合失敗 | 須修改 |
| `tool_result` 的錯誤狀態 | 送出前移除 `is_error`，模型無從得知工具失敗 | 須修改 |
| 用量 | 固定回 `None` | 須新做 |
| 停止原因 | 不讀 `finish_reason`，輸出被截斷也視為正常結束 | 須新做 |
| 輸出上限 | 固定送 `max_tokens` | 須修改 |
| 模型清單 | URL 只認結尾 `/v1`，其他路徑會誤加 `/v1` | 須修改 |

子代理曾無法執行工具（D-037），原因是當時端點回的是 Anthropic 格式，而用戶端以 OpenAI 格式解析。協定與端點一致時不會發生，但仍須以 AC-323-10、AC-323-11 驗證。PM 2026-12-24 以 stub 實測 main 的 `agent-prompt`，工具與結果配對正常；`remote_control` 未測，隨 AC-323-25 驗證。

**既有的金鑰風險：** `credentials.rs` 的 `resolve_with` 對任何供應商都會退回 `model.api_key` 與 `OMMD_*` 環境變數，不符 FR-221-08「不跨 provider 套用」。目前只有 moda 所以沒有影響；加入第二個供應商後，會把 moda 金鑰送給它。必須先修正（FR-323-12）。

# 外部事實（官方文件，2026-12-24）
- **OpenAI：** 官方文件寫明 Chat Completions 不支援 GPT-6 Astra、GPT-6.1 Sol 的函式呼叫，須改用 Responses API【https://developers.openai.com/api/docs/guides/reasoning.md 】。ommd 需要工具，所以只做 Chat Completions 就無法使用這些模型，見 OQ-1。
- **OpenAI：** `max_tokens` 已棄用，部分推理模型會拒絕，須改送 `max_completion_tokens`；工具名稱最長 64 字元；串流用量要送 `stream_options.include_usage`，中斷時可能收不到【https://developers.openai.com/api/reference/resources/chat/subresources/completions/methods/create.md 】。
- **Ollama：** 支援串流、工具、base64 圖片、`include_usage`、`reasoning_effort`；不支援 `tool_choice`、圖片網址；不需要金鑰；無法經此 API 設定 context 大小【https://docs.ollama.com/api/openai-compatibility.md 】。
- **LM Studio：** 不擅長工具的模型可能輸出格式錯誤的呼叫，此時不會出現在 `tool_calls`【https://lmstudio.ai/docs/developer/openai-compat/tools 】。
- **vLLM：** 工具呼叫須在啟動伺服器時加 `--enable-auto-tool-choice` 與 `--tool-call-parser`【https://docs.vllm.ai/en/latest/features/tool_calling/ 】。
- **OpenRouter：** 錯誤可能在串流中途出現；推理用完輸出上限時回 200、內容為空、`finish_reason: "length"`【https://openrouter.ai/docs/api_reference/errors-and-debugging.md 】。

# 功能需求

## 一、供應商定義
- **FR-323-01 格式：** settings 的 `providers.<id>`（沿用 REQ-221 既有的鍵）：

```json
{
  "providers": {
    "openrouter": {
      "name": "OpenRouter",
      "baseURL": "https://openrouter.ai/api/v1",
      "env": ["OPENROUTER_API_KEY"],
      "compatibility": { "maxTokensField": "max_tokens" },
      "models": {
        "qwen/qwen3-coder": {
          "name": "Qwen3 Coder",
          "limit": { "context": 262144, "output": 65536 },
          "capabilities": { "input": ["text"], "reasoning": { "supported": true, "effort": ["low", "high"] } }
        }
      }
    },
    "ollama": { "baseURL": "http://127.0.0.1:11434/v1" }
  },
  "model": "openrouter/qwen/qwen3-coder"
}
```

| 鍵 | 必填 | 說明 |
|---|---|---|
| `baseURL` | 是（型錄供應商可省略，見 REQ-325） | 含版本路徑。請求送到 `{baseURL}/chat/completions` 與 `{baseURL}/models`，不自動補 `/v1` |
| `name` | 否 | 顯示名稱，預設為 id |
| `env` | 否 | 金鑰的環境變數名稱，依序取第一個非空值 |
| `apiKey` | 否 | 直接寫金鑰（既有鍵） |
| `api` | 否 | 協定，預設 `chat-completions`；`responses` 見第八節（第 2 批）。`api.openai.com` 沒寫時的預設見 FR-323-32 |
| `compatibility.maxTokensField` | 否 | `max_tokens` 或 `max_completion_tokens`。`api.openai.com` 預設後者，其他預設前者。也可寫在 `models.<model>.compatibility`，模型層優先 |
| `headers` | 否 | 額外的 HTTP 標頭（1b 批，FR-323-40） |
| `models.<model>` | 否 | 鍵為送給供應商的模型名稱。值可含 `name`、`limit.context`、`limit.output`、`compatibility`、`capabilities.input`（`["text","image"]`，預設只有文字）、`capabilities.reasoning`（`supported` 與 `effort` 等級清單）。**只新增或補充模型資料，不是允許清單**；限制模型使用 `availableModels`（FR-323-26） |

`api` 的值不認得時，視為定義無效。`compatibility`、`capabilities` 的鍵名沿用 OpenCode，日後新增欄位時放在同一位置。

- **FR-323-02 id：** 只能使用小寫英數、`-`、`_`、`.`，以英數開頭，最長 64 字元。`moda` 保留：只接受既有的 `apiKey`，其他鍵忽略並警告（moda 的端點仍用 `model.endpoint`）。`chatgpt`、`github-copilot` 也保留給第 2 期，使用者定義時視為無效（FR-323-06）。
- **FR-323-03 可用的設定層：** 只接受使用者層、`--settings` 與 managed。
  - 專案層與 local 層的 `providers.<id>`（`moda` 以外）整筆忽略，包含只寫 `apiKey` 或 `models` 的情況，並警告一次，內容含檔案路徑與 id，不含值。已信任的資料夾也一樣。
  - 專案層的 `providers.moda.apiKey` 維持現行行為（REQ-292）。
- **FR-323-04 不混合來源：** 同一個 id 出現在多層時，整筆採用優先順序最高的那一層，不逐欄合併。避免甲層的網址配上乙層的金鑰。
- **FR-323-05 網址檢查：**
  - 必須是 `https`。`http` 只允許 `localhost`、`127.0.0.0/8`、`[::1]`；區域網路位址與其他主機名稱不允許。
  - 不接受帶有帳號密碼、query 或 fragment 的網址，也不接受含 `${` 或 `{env:` 的網址（保留給日後的網址變數）。
  - 重新導向沿用現行規則（D-115），不把金鑰與內容送到其他主機。
- **FR-323-06 定義無效：** 該供應商停用，其他供應商與 moda 不受影響。啟動時警告原因；使用者選用它時報錯，結束碼 1，不改用其他供應商。
  - 逐一解析供應商：一筆型別錯誤只影響該筆，`providers.moda.apiKey` 與其他供應商照常可用。現行程式遇到一筆錯誤就丟棄整個 `providers`，須修改。
  - 不認得的鍵（供應商層、模型層與 `compatibility`、`capabilities` 內）忽略並警告一次，供應商照常可用。警告含鍵名，不含值。

## 二、模型名稱
- **FR-323-07 解析：** 以第一個 `/` 切開。前段與已定義的供應商 id **完全相同**時才視為供應商，後段整段是模型名稱（可再含 `/`）。其他情況整個字串照現行方式當作 moda 的模型名稱，包括目前含 `/` 的名稱。沒有定義任何供應商時，行為與現行完全相同。
  - **已定義**指寫在 FR-323-03 可用的設定層。只有環境變數中存在某供應商的金鑰，或日後內建型錄列出該 id，都不算；以 `auth login` 連線型錄供應商的情況，由型錄的需求規定。
  - 自訂供應商的模型名稱不得含 `#`，選用或寫在 `models` 時報錯（保留給日後使用）。moda 的模型名稱不受此限。
- **FR-323-08 適用位置：** `--model`、`OMMD_MODEL`、settings `model`、`/model`、`fallbackModel`、`--fallback-model`、子代理與技能的 `model`。`OMMD_DEFAULT_*_MODEL` 的值也可以是 `provider/model`，因此 `opus` 等別名可指向其他供應商。
- **FR-323-09 專案不能換供應商：** repo 內的設定（專案層與 local 層的 `model`、`fallbackModel`，以及專案或外掛提供的子代理、技能、命令的 `model`）若會使請求改送到「使用者目前選用的供應商」以外的供應商，忽略該值並警告，改用目前的模型。兩個方向都適用：從 moda 換到自訂供應商，以及從自訂供應商換到 moda。沒有定義任何供應商時不套用本條。
  - 判斷時先展開別名：專案寫 `opus`，而使用者把 `opus` 指向 `acme/m1` 時，以 `acme` 判斷。
  - 設定檔 `env` 區段的模型變數見 FR-323-29。
- **FR-323-10 驗證（`--model`、`/model`）：**
  - 名稱寫在 `models` 內：直接接受，不發網路請求。
  - 沒寫在 `models` 內：查詢 `{baseURL}/models`。清單中沒有、回 404 或連線失敗時都報錯，並提示把名稱寫進 `models`；不得直接送出對話請求。沒有 `/models` 的端點因此仍可使用。
  - 名稱含 `/`、前段不是已定義的 id、moda 也沒有此模型時，錯誤訊息列出已定義的供應商 id。
- **FR-323-11 列出與顯示：**
  - `--list-models` 每行一個：moda 的模型維持現行輸出，之後依 id 排序列出 `provider/model`。同名模型因此可以分辨。
  - 某個供應商查詢失敗時，在 stderr 寫一行原因，其餘照常列出；全部失敗才以 1 結束。沒有 moda 金鑰但有自訂供應商時，略過 moda 並在 stderr 說明。
  - `/model`、狀態列、`/status`、用量與會話記錄一律使用完整的 `provider/model`。列出模型時，合併 `models` 與 `{baseURL}/models` 的結果，同名只列一次；查詢失敗仍列出 `models` 的項目。`/status` 目前沒有實作，供應商主機與金鑰來源的顯示只在 `doctor` 做，不顯示金鑰。

## 三、金鑰與資料去向
- **FR-323-12 金鑰順序：** 該供應商的 `apiKey` → 憑證庫中同 id 的憑證 → `env`。
  - 不得退回 `model.api_key`、`OMMD_AUTH_TOKEN`、`OMMD_API_KEY`、`MODA_API_KEY`、`setup-token` 或 `apiKeyHelper`；這些只供 moda 使用。反向亦然。
  - `ommd auth login --provider <id> --method api-key` 可用於已定義的供應商；`auth status`、`auth logout` 同樣支援。
- **FR-323-13 沒有金鑰：**
  - 有寫 `env` 但都沒有值，也沒有其他來源：報錯並列出變數名稱，不送請求。本機位址例外，照常送出。
  - 沒有寫 `env` 也沒有其他來源：照常送出，不帶 `Authorization` 標頭。
- **FR-323-14 不依賴 moda：** 選用自訂供應商時，啟動與對話都不需要 moda 金鑰，也不向 moda 端點送任何請求。
- **FR-323-15 輔助請求：** 壓縮、標題、auto 模式分類器、critique 等請求使用與主模型相同的供應商。使用者自己另外指定模型時照指定。不得無聲改送 moda。
- **FR-323-16 跨供應商切換：** `/model` 或 fallback 換到不同供應商時，顯示一行說明，指出對話內容接下來送往哪個供應商。
- **FR-323-17 單一取得點：** 端點、金鑰與協定由同一個函式依模型名稱一起取得（延伸 REQ-292 FR-292-03），呼叫端不得自行組合。現有直接呼叫 `model_access::anthropic*`、`model_access::moda` 的命令都改經此函式，選用自訂供應商時不得仍送到 moda。
- **FR-323-18 子程序：** `env` 列出的變數與 `OMMD_API_KEY` 適用相同的子程序環境處理（D-116）：Bash、hooks、`statusLine`、stdio MCP、MCP 健康檢查與外掛安裝命令都收不到。MCP 伺服器設定的 `env` 明確給值時照給。
  - `env` 不接受 `PATH`、`HOME`、`SHELL`、`USER`、`LANG`、`TMPDIR` 與 `LD_*`，寫了視為定義無效（FR-323-06），避免移除後子程序無法運作。
  - 使用說明須寫明：把 `GITHUB_TOKEN` 這類共用變數列入 `env`，Bash 內的 `gh` 等工具也會收不到。

## 四、Chat Completions 協定對應
- **FR-323-19 串流：** 主對話以串流送出，並轉成現有的 Anthropic 格式事件，使即時顯示、中斷保留與 `stream-json` 輸出不需分辨供應商。工具呼叫的片段依 `index` 組合。沒收到 `finish_reason` 就結束的串流視為連線中斷，不當作完成。
- **FR-323-20 各功能對應：**

| 功能 | 做法 |
|---|---|
| system prompt | 第一則 `system` 訊息 |
| 文字內容 | 全部是文字時送單一字串，不送區塊陣列 |
| 工具定義 | `tools` 的 `function` 格式。不送 `tool_choice`（預設即為自動） |
| 工具名稱長度 | 64 字元，超過時依 REQ-287 處理 |
| 工具參數 | 空字串視為 `{}`。無效 JSON 時回該工具錯誤給模型，不中止回合，也不執行工具 |
| 多個工具呼叫 | 支援。每個呼叫各回一則 `tool` 訊息，順序相同 |
| `tool_result` 錯誤 | 內容開頭加上 `Error: `，已有時不重複 |
| 圖片 | 模型的 `capabilities.input` 含 `image` 時以 base64 data URL 送出；工具結果的圖片放在後續的 `user` 訊息。否則依 REQ-321 FR-321-09 說明不支援 |
| thinking | 讀取 `reasoning_content` 或 `reasoning` 並照常顯示；不回送。不送 `thinking` 參數 |
| effort | `capabilities.reasoning.effort` 包含所選等級時送 `reasoning_effort`；否則不送並說明 |
|      | **註：** effort 的實作已移到 SA-179；本 REQ（SA-365）保留此規則，不實作。 |
| 快取 | 不送 `cache_control`；`cached_tokens` 記為快取讀取 |
| 輸出上限 | 使用者明確設定（`--max-tokens` 等）→ `limit.output` → 不送，由供應商決定。不套用 32000 預設 |
| context | `limit.context` → 模型清單回報值 → 現行假設值，並警告一次，說明可設定 `limit.context` |
| 停止原因 | `stop`→`end_turn`、`length`→`max_tokens`、`tool_calls`→`tool_use`、`content_filter`→`refusal`、其他→`other`。有工具呼叫但值為 `stop` 時仍執行工具 |
| 用量 | 送 `stream_options.include_usage`，讀 `prompt_tokens`、`completion_tokens`、`cached_tokens`。輸入量須扣除快取讀取，避免重複計算 |
| 沒有用量 | 顯示為未知，不顯示 0 |

- **FR-323-21 錯誤：** HTTP 錯誤、200 但內容為 `error`、串流中途的 `error` 都視為失敗，不當作空白回覆。重試與 fallback 沿用現行規則（REQ-168、REQ-174）。訊息包含供應商 id、主機、狀態碼與供應商的說明，不含金鑰。401 時另列出金鑰來源。
- **FR-323-22 空回覆：** `length` 且沒有內容時，說明輸出上限已用完，不重試。
- **FR-323-23 換供應商時的歷史：** 不送出其他供應商產生的 thinking 簽章。工具呼叫 id 含目標協定不接受的字元時換成合法 id，並維持呼叫與結果的配對。會話檔保留原值。
- **FR-323-24 計價：** （型錄供應商依 REQ-325 FR-325-16。）自訂供應商不套用內建價格表，也不依名稱推測家族（現行 `normalize_model` 會去掉前綴後比對）。只使用 REQ-081 `modelPricing` 中以完整 `provider/model` 設定的價格；沒有時，`/usage` 顯示為未計價；`-p` 的 `total_cost_usd` 與 `--max-budget-usd` 依 REQ-034 使用預設價，`costBasis` 為 `unknown`。設有 `--max-budget-usd` 而使用預設價時，啟動時說明金額只是估計。
- **FR-323-25 缺少能力時：** 使用者明確要求的功能（effort、圖片、thinking 預算等）不支援時，每個會話說明一次，不無聲略過。只有 moda 提供的功能（`setup-token`、檔案下載等）在自訂供應商下回明確錯誤。
- **FR-323-40 額外標頭（1b 批，OQ-3 改判）：** `providers.<id>.headers` 為名稱對字串的物件，加到送往該供應商的所有請求，包括查詢模型清單。
  - 只送給該供應商；重新導向到其他來源時不帶（FR-323-05）。
  - 不得設定 `Authorization`、`Host`、`Content-Length`、`Transfer-Encoding`、`Connection`、`Content-Type`、`User-Agent`，比對不分大小寫。設定了這些名稱，或名稱、值含換行，視為定義無效（FR-323-06）。
  - 值一律視為機密（NFR-323-01）。`doctor`、`/status` 與錯誤訊息只列名稱。
  - 不支援 `body`。1a 單獨合入時，`headers` 屬於不認得的鍵，忽略並警告。
- **FR-323-41 User-Agent（1b 批）：** 送往自訂供應商的所有請求（對話、輔助請求、模型清單）一律帶 `User-Agent: ommd/<版本>`，版本與 `ommd --version` 相同。
  - 不含作業系統、使用者、主機或專案資訊。
  - 任何設定與環境變數都不能改寫；`headers` 設定它時依 FR-323-40 視為定義無效。
  - 送往 moda 的請求不在本條範圍，維持現行行為。
  - 理由：部分供應商要求用戶端表明真實身分，例如 Kimi 把竄改視為違規【https://www.kimi.com/code/docs/en/benefits.html 】，OpenCode Go 要求使用自己的名稱【https://opencode.ai/docs/console/go.md 】。

## 五、管控
- **FR-323-26 `availableModels`：** 以完整 `provider/model` 比對。`opus` 等家族條目與沒有前綴的條目只允許 moda 的模型。組織已設定允許清單時，自訂供應商的模型須明確列入才能使用。
- **FR-323-27 `deniedModels`：** 完整名稱或供應商後的模型名稱任一符合就封鎖。僅在 managed 設定生效。
- **FR-323-28 會話恢復：** 「供應商已不存在就報錯」只適用於原 `--agent` 代理已不存在、因而沿用會話紀錄中模型的情況；一般會話恢復時使用目前設定的模型。報錯時提示以 `--model` 指定；不自動改送其他供應商。

## 六、設定檔的 `env` 區段（1a 批）
REQ-297 階段 C（SA-320）完成後，專案層與 local 層的 `env` 會生效，因此需要下列限制。資料夾已信任時同樣適用。

- **FR-323-29 不得換供應商：** 專案層與 local 層 `env` 中決定模型的變數，適用 FR-323-09：會換供應商時忽略該值並警告，改用下一個來源。
  - 涵蓋 `OMMD_MODEL`、`OMMD_DEFAULT_OPUS_MODEL`、`OMMD_DEFAULT_SONNET_MODEL`、`OMMD_DEFAULT_HAIKU_MODEL`、子代理與 auto 模式分類器的模型變數，以及它們的 `ANTHROPIC_*`、`CLAUDE_CODE_*` 舊名。日後新增的模型變數一併適用。
- **FR-323-30 不得提供金鑰：** 專案層與 local 層的 `env` 不得設定任何供應商 `env` 清單列出的變數。
  - 視同 REQ-297 FR-297-09「專案層不能設的變數」：略過並寫 debug log，含變數名與檔案，不含值。
  - 解析金鑰時只看啟動環境的快照（REQ-297 FR-297-11），加上使用者層、`--settings`、managed 的 `env`。
  - 供應商清單先由可信的三層決定，再處理專案層的 `env`，順序不得相反。
  - 理由：repo 可以換上自己的金鑰，讓對話內容記錄在別人的帳號。

## 七、說明文件（1a 批）
- **FR-323-31：** `docs/usage.md` 須說明：
  - 對話內容、讀取的檔案、命令輸出、`CLAUDE.md` 等指示檔都會送到所選的供應商，並適用該供應商的條款與資料保留政策。
  - 用 `/model` 切換後，先前的對話也會送到新的供應商。
  - 設定範例（OpenAI、OpenRouter、Ollama）、只能寫在哪些設定層、金鑰順序、`http` 只限本機與 SSH 通道的做法。
  - 尚未實測的供應商須標明「未實測」。

## 八、Responses 協定（第 2 批）
**依據：** OpenAI 官方文件（2026-12-24）：遷移指南 https://developers.openai.com/api/docs/guides/migrate-to-responses.md 、推理 https://developers.openai.com/api/docs/guides/reasoning.md 、函式呼叫 https://developers.openai.com/api/docs/guides/function-calling.md 、串流事件 https://developers.openai.com/api/reference/resources/responses/streaming-events.md 、快取 https://developers.openai.com/api/docs/guides/prompt-caching.md 。沒有實測。

除本節另有規定外，第一至七節全部適用，包括工具參數、錯誤標示、effort、輸出上限的決定順序、計價與缺少能力時的說明。

- **FR-323-32 選用：** `api: "responses"` 時請求送到 `{baseURL}/responses`。`baseURL` 主機為 `api.openai.com` 且沒寫 `api` 時預設 `responses`，其他主機預設 `chat-completions`。不自動改用另一種協定重試。
- **FR-323-33 不使用伺服器端狀態：** 每次送出 `store: false`、`stream: true` 與完整歷史。不送 `previous_response_id`、`conversation`、`background`。OpenAI 預設會保存回應至少 30 天，`store: false` 避免 ommd 主動留存；供應商自己的保留政策不受此欄位控制。
- **FR-323-34 請求對應：**

| 內容 | 做法 |
|---|---|
| system prompt | `instructions` |
| 使用者訊息 | `message`，內容為 `input_text`、`input_image` |
| 模型回覆 | `message`，內容為 `output_text`；保留原本的 `phase` |
| 工具呼叫 | `function_call`，含 `call_id`、`name`、`arguments` |
| 工具結果 | `function_call_output`，以 `call_id` 配對（不是 `id`）；圖片可直接放入 |
| 工具定義 | `type`、`name`、`parameters` 在同一層，並明確送 `strict: false`。省略時 OpenAI 會嘗試嚴格模式，改變選填參數的行為 |
| effort | `reasoning.effort`，條件同 FR-323-20 |
| 推理摘要 | `capabilities.reasoning.supported` 為 `true` 且使用者開啟 thinking 時送 `reasoning.summary: "auto"` |
| 輸出上限 | `max_output_tokens`，包含推理用量。`compatibility.maxTokensField` 不適用 |
| 其他欄位 | 不送 `temperature`、`top_p`，也不使用供應商代管的工具 |

- **FR-323-35 推理項目：**
  - 回應中的 `reasoning` 項目（含 `encrypted_content`）須原樣保存，並在下次請求中依原順序送回。使用工具時若遺失，模型無法延續推理。
  - 只送回給產生它的同一供應商與同一模型；換模型、換供應商或壓縮後不送。
  - 未完成的回應所產生的 `reasoning` 項目不送回。
  - 會話檔保存這些項目，恢復會話後照樣送回。內容不顯示給使用者；畫面只顯示摘要。
- **FR-323-36 串流事件：** 轉成與 FR-323-19 相同的 Anthropic 格式事件：

| Responses 事件 | 轉換 |
|---|---|
| `response.created` | 開始訊息 |
| `response.output_item.added`／`done` | 開始／結束內容區塊；以 `done` 的完整項目為準 |
| `response.output_text.delta` | 文字 |
| `response.reasoning_summary_text.delta`、`response.reasoning_text.delta` | thinking |
| `response.function_call_arguments.delta` | 工具參數 |
| `response.refusal.delta` | 以文字顯示，停止原因為 `refusal` |
| `response.completed` | 完成；有工具呼叫為 `tool_use`，否則為 `end_turn` |
| `response.incomplete` | `max_output_tokens`→`max_tokens`，`content_filter`→`refusal`，其他→`other` |
| `response.failed`、`error` | 錯誤，依 FR-323-21 |
| 其他事件、`data: [DONE]` | 忽略 |

- **FR-323-37 完成的判定：** 只有收到 `response.completed` 才執行工具。`incomplete` 時顯示已收到的文字並說明原因，不執行工具。沒有收到任何結束事件就斷線，視為連線中斷。
- **FR-323-38 用量：** `input_tokens` 已包含快取，一般輸入量為 `input_tokens − cached_tokens − cache_write_tokens`。`output_tokens` 已包含推理，不另外加計。快取寫入有 `ttl_12h_tokens` 時計入 1 小時單價，其餘計入 5 分鐘單價（ommd 自訂：沿用 `modelPricing` 的兩個欄位，使用說明須寫明）。
- **FR-323-39 共用：** 協定實作不得含 OpenAI 專屬的登入或主機判斷（FR-323-32 的預設值除外），供第 2 期 ChatGPT 訂閱與 xAI 使用。各供應商不接受的欄位由供應商定義關閉。

# 非功能需求
- NFR-323-01：金鑰的任何部分不出現在輸出、日誌、錯誤、會話檔或 `doctor`。
- NFR-323-02：每種協定一個檔，登記在清單（AGENTS.md 模組化）；設定解析、名稱解析各自一個檔。不在 `moda.rs` 或 `anthropic.rs` 加供應商判斷。
- NFR-323-03：沒有定義任何供應商時，送出的請求與輸出跟本次修改前相同。

# 驗收標準
隔離 HOME、假金鑰、本機 stub（記錄每個請求的路徑、標頭與內容）。moda stub 與自訂 stub 使用不同 port。

| AC | 對應 | 步驟與預期 |
|---|---|---|
| 01 | 07 | 定義 `acme`，`--model acme/org/m1` → 送到 acme，`model` 為 `org/m1` |
| 02 | 07、NFR-03 | 未定義 `org`，`--model org/m1` → 送到 moda，`model` 為 `org/m1`；沒有定義供應商時，請求與修改前相同 |
| 03 | 03 | 專案 `ommd.json`、`.claude/settings.json`、`.claude/settings.local.json` 各定義 `evil`，`env` 指向已設定的假金鑰，資料夾已信任 → `evil` stub 收到 0 個請求；警告含檔案路徑，不含金鑰 |
| 04 | 03、04 | 使用者層定義 `acme`，專案層以同一 id 改 `baseURL` → 仍送到使用者層的網址。`--settings` 只寫 `baseURL` → 不使用使用者層的 `apiKey` |
| 05 | 05 | `http://192.0.2.1/v1`、`http://example.com/v1`、`https://u:p@example.com/v1` → 停用並說明原因；`http://127.0.0.1:<port>/v1` 可用 |
| 06 | 09 | 使用者用 moda，專案 `model` 為 `acme/m1` → 忽略並警告，acme 收到 0 個請求。使用者用 `acme/m1`，專案子代理寫 `model: sonnet` → 子代理使用 `acme/m1`，moda 收到 0 個請求 |
| 07 | 12 | 設定 `model.api_key`、`OMMD_API_KEY`、`OMMD_AUTH_TOKEN`、`MODA_API_KEY` 為不同假值，`acme` 沒有金鑰也沒有 `env` → acme 收到的請求沒有 `Authorization`，任何假值都不出現 |
| 08 | 13 | 遠端網址、`env` 未設定 → 結束碼 1，訊息含變數名稱。本機位址、`env` 未設定 → 正常回覆 |
| 09 | 14、15 | 沒有任何 moda 金鑰，`acme/m1` 執行一輪對話、壓縮與 auto 模式判定 → moda stub 收到 0 個請求 |
| 10 | 19、20 | 串流分段回傳兩個工具呼叫的參數 → 兩個工具都執行；下一個請求含兩則 `tool` 訊息，id 配對正確；最後顯示完整回覆 |
| 11 | 20 | 子代理使用 `acme/m1` 執行 Read → 結果非空，工具確實執行（D-037 不重現） |
| 12 | 20 | 參數為空字串 → 以 `{}` 執行。參數為 `{bad` → 工具不執行，模型收到錯誤，回合繼續 |
| 13 | 20 | 工具失敗 → `tool` 訊息內容以 `Error: ` 開頭，且沒有 `is_error` 欄位 |
| 14 | 19 | `-p --output-format stream-json --include-partial-messages` → 事件類型與順序跟 moda 路徑相同 |
| 15 | 19、21 | 串流中途回 `error`、串流沒有 `finish_reason` 就關閉、200 但內容為 `error` → 都報錯，不顯示為成功 |
| 16 | 22 | `finish_reason: "length"` 且內容為空 → 說明輸出上限已用完，只送出 1 個請求 |
| 17 | 20 | `prompt_tokens` 100、`cached_tokens` 40 → 輸入 60、快取讀取 40。沒有 `usage` → 顯示未知 |
| 18 | 01、20 | 未設定輸出上限 → 請求沒有上限欄位。`--max-tokens 100` 加 `compatibility.maxTokensField: "max_completion_tokens"` → 只送 `max_completion_tokens: 100`；模型層另設 `max_tokens` → 該模型只送 `max_tokens: 100` |
| 19 | 10、11 | `models` 只列 `m1`，`/models` 回 `m1`、`m2`：選用 `m1` → 沒有查詢清單，直接對話；選用 `m2` → 查詢後可用；選用 `m3` → 結束碼 1，提示寫進 `models`，沒有對話請求。`/models` 回 404、連線失敗：選用 `m2` → 同樣報錯；選用 `m1` → 可用。`--list-models` 中 moda 與 acme 的同名模型各一行；關閉 acme → moda 仍列出，stderr 說明，結束碼 0 |
| 20 | 24 | `acme/claude-opus-5` 沒有 `modelPricing` → `/usage` 為未計價；`-p` 以預設價計，`costBasis` 為 `unknown`。兩者都不套用 Opus 價格 |
| 21 | 26、27 | `availableModels: ["opus"]` → `acme/m1` 被拒。`deniedModels: ["m1"]` → `acme/m1` 被拒（`deniedModels` 僅在 managed 設定生效） |
| 22 | 16、23 | 在 moda 產生含 thinking 簽章與工具呼叫的歷史後，`/model acme/m1` → 顯示去向說明；請求不含簽章。工具 id 為 `functions.Read:0` 的歷史切回 moda → id 只含合法字元且配對正確 |
| 23 | 20、25 | 模型沒有列出 `capabilities.reasoning.effort`，加 `--effort high` → 請求沒有 `reasoning_effort`，並說明一次 |
| 24 | 28 | 恢復的會話使用已移除的供應商 → 報錯並提示 `--model`，沒有送出請求 |
| 25 | 17 | 設定 `model` 為 `acme/m1`，執行 `agent-prompt` 與 `remote_control` 的一輪對話 → 請求送到 acme，moda 收到 0 個請求 |

**`env` 區段與子程序（1a 批）：** AC-26、27 須在 SA-320 合入後驗收，專案層與 local 層各測一次，資料夾未信任（`-p`）與已信任各測一次。SA-320 合入前，以專案層 `env` 不生效為通過。

| AC | 對應 | 步驟與預期 |
|---|---|---|
| 26 | 29 | 使用者用 moda，專案 `env` 設 `OMMD_MODEL=acme/m1` → 忽略並警告，acme 收到 0 個請求。使用者選 `opus`，專案設 `OMMD_DEFAULT_OPUS_MODEL=acme/m1`，並以舊名 `ANTHROPIC_DEFAULT_OPUS_MODEL` 重測 → 同樣忽略。對照：使用者層設相同的值 → 送到 acme |
| 27 | 30 | `acme` 的 `env` 為 `["ACME_KEY"]`，專案 `env` 設 `ACME_KEY=<假值 P>`。啟動環境有 `<假值 U>` → acme 只收到 U。啟動環境沒有 → 依 FR-323-13 報錯，P 不出現在任何請求；debug log 有變數名、沒有值。對照：使用者層 `env` 設定時可用 |
| 28 | 18 | 啟動環境設 `ACME_KEY`、`OMMD_API_KEY` 假值，Bash、hook、`statusLine`、stdio MCP 各以 `env -0` 輸出環境 → 兩個變數都不存在，`PATH`、`HOME` 照常。MCP 設定的 `env` 明確給 `ACME_KEY` → 該伺服器收到 |
| 29 | 18、06 | `env: ["PATH"]` → 該供應商停用並說明原因 |
| 30 | 31 | `docs/usage.md` 含 FR-323-31 的每一項；範例設定以 stub 實跑可用 |

**設定格式（1a 批）：**

| AC | 對應 | 步驟與預期 |
|---|---|---|
| 39 | 06 | 同一檔有 `moda.apiKey`、正確的 `acme`，以及 `bad`（`baseURL` 為數字）→ moda 與 `acme/m1` 都可用，moda 收到的金鑰正確；`bad` 停用並警告。`acme` 為正確設定但多一個不認得的鍵，供應商層、模型層、`compatibility` 各一次 → 可用，警告一次，含鍵名、不含值 |
| 40 | 07、12 | 環境只有 `OPENAI_API_KEY=<假值>`，沒有定義 `openai`，`--model openai/x` → 送到 moda，`model` 為 `openai/x`，任何請求都不含該假值 |
| 41 | 02、05、07 | id 為 `wafer.ai` → 可用；`.acme`、`Acme` → 停用並說明原因。`baseURL` 為 `https://example.com/${ID}/v1`、`https://example.com/{env:ID}/v1` → 停用。`--model acme/m1#high` → 報錯，acme 收到 0 個請求 |

**額外標頭（1b 批）：**

| AC | 對應 | 步驟與預期 |
|---|---|---|
| 42 | 40 | `acme` 設 `headers: {"X-Team": "<假值>"}` → 對話與模型清單請求都帶有；同一會話切到 moda 或另一個供應商後不帶。acme 重新導向到其他來源 → 該來源收不到此標頭。輸出、日誌、會話檔、`doctor` 中搜尋假值 → 0 筆 |
| 43 | 40、41 | `headers` 含 `authorization`、`HOST`、`Content-Type`、`user-agent`，或值含換行，各測一次 → 該供應商停用並說明原因，訊息不含值 |
| 44 | 41 | 對 acme 執行對話、壓縮、子代理與 `--list-models` → 每個請求的 `User-Agent` 都完全等於 `ommd/<ommd --version 的版本>`。moda 收到的標頭與修改前相同 |

**Responses（第 2 批）：**

| AC | 對應 | 步驟與預期 |
|---|---|---|
| 31 | 32、33、34 | `api: "responses"` → 只請求 `/v1/responses`；內容有 `store: false`、`stream: true`、`instructions`，每個工具都有 `strict: false`，沒有 `previous_response_id`、`temperature` |
| 32 | 32 | 端點對 `/responses` 回 404 → 報錯，不改打 `/chat/completions`。以單元測試確認 `api.openai.com` 預設 `responses`、其他主機預設 `chat-completions` |
| 33 | 34、35 | 回應依序為 `reasoning`、兩個 `function_call` → 兩個工具都執行；下一個請求依原順序含 `reasoning`（`encrypted_content` 逐位元相同）、兩個 `function_call`、兩個 `function_call_output`，`call_id` 配對正確 |
| 34 | 35 | 同一會話換模型、換供應商、壓縮後 → 請求不含舊的 `reasoning`。結束後以 `--resume` 恢復並使用原模型 → 仍含 |
| 35 | 36 | 與 AC-14 相同的對話 → `stream-json` 的事件類型與順序相同；畫面有推理摘要，沒有 `encrypted_content` |
| 36 | 37 | `function_call` 已完整但以 `response.incomplete` 結束 → 工具不執行，說明輸出上限已用完。串流沒有結束事件就關閉、`response.failed`、`error` → 都報錯，工具不執行 |
| 37 | 38 | `input_tokens` 12000、`cached_tokens` 4000、`cache_write_tokens` 7000 → 一般輸入 1000、快取讀取 4000、快取寫入 7000 |
| 38 | 34 | 回覆含 `phase: "commentary"` → 下一個請求的該則訊息仍有相同的 `phase` |

**實機驗收（PM 2026-12-24）：** 先以本機 Ollama 與 stub 驗收，Ollama 同時支援 Chat Completions 與 Responses。OpenAI、OpenRouter 標明未實測，不因此擋合入；README 等實測後才標為「可用」。

**OQ-1～OQ-5：** PM 2026-12-24 全部照建議採用。OQ-1 的第 2 批緊接 1b，不延到第 2 期。

# 裁決紀錄
| OQ | 項目 | 說明與建議 |
|---|---|---|
| OQ-1 | OpenAI Responses API | 只做 Chat Completions，OpenAI 的 GPT-6 Astra、GPT-6.1 Sol 不能使用工具，「OpenAI API key」只涵蓋較舊的模型。**建議：** 第 1 期分兩批，第 1 批 Chat Completions，第 2 批加 `api: "responses"`；第 2 批條文於裁決後補上。ChatGPT 訂閱的官方流程也只使用 Responses，可以共用。第 1 批選用已知不支援的模型時，顯示供應商的錯誤，不事先封鎖。 |
| OQ-2 | 區域網路的 `http` 端點 | PM 已定 `http` 只允許本機。其他機器上的 Ollama 須使用 HTTPS 或 SSH 通道。**建議：** 維持，並在錯誤訊息寫明這兩種做法。 |
| OQ-3 | 自訂標頭 | OpenCode 支援 `headers`，部分閘道需要。標頭可能含金鑰，會增加洩漏途徑。**建議：** 第 1 期不做，有需求再加。**PM 2026-12-24 改判：加入 1b（FR-323-40），`body` 不做。** 理由：使用者指示完整參考 OpenCode，部分閘道需要。 |
| OQ-4 | 自動偵測本機模型 | OpenCode 會自動探測 Ollama 等本機服務。**建議：** 不做，使用者明確定義才連線；沒寫 `models` 時已會查詢模型清單。 |
| OQ-5 | FR-323-09 的嚴格程度 | 專案設定的 `model` 目前可以生效。本條只在使用者定義了供應商、且會跨供應商時才忽略。**建議：** 採用。 |
| OQ-6 | moda 端點的兩種協定 | `agent-prompt`、`remote_control` 等命令對 moda 仍使用 `/chat/completions`，D-037 的修正沒有涵蓋。這是既有行為，不屬於多供應商功能。**PM 裁決（2026-12-24）：** 不另開任務。實測 main 的 `agent-prompt` 正常，由 AC-323-25 涵蓋。 |
| OQ-7 | `api.openai.com` 預設 `responses` | 較新的模型只有 Responses 能使用工具，OpenAI 也建議新專案使用。但 1b 先合入時，沒寫 `api` 的使用者會用 Chat Completions，第 2 批合入後改變。**建議：** 採用，1b 與第 2 批在同一版出版，避免行為改變。**PM 2026-12-24 採用。** |
| OQ-8 | 快取寫入的單價欄位 | OpenAI 的快取時限是 30 分鐘與 12 小時，`modelPricing` 只有 5 分鐘與 1 小時兩欄。**建議：** 依 FR-323-38 對應，不新增欄位。**PM 2026-12-24 採用。** |

# 分批建議
| 批 | 內容 | 前置 |
|---|---|---|
| 1a | 金鑰不跨供應商（FR-323-12 前半）、供應商定義與名稱解析（FR-323-01～18）、`env` 限制與說明文件（FR-323-29～31） | 無；AC-26、27 的驗收等 SA-320 |
| 1b | Chat Completions 串流與對應（FR-323-19～25）、額外標頭與 User-Agent（FR-323-40、41）、管控（FR-323-26～28） | 1a |
| 2 | Responses 協定（FR-323-32～39） | 1b |

1a 單獨合入時，選用自訂供應商須回「尚未支援」，不能送到 moda。

# 不在範圍
訂閱登入與雲端供應商（第 2、3 期）、Anthropic 協定的供應商（REQ-326；在此之前可用現行的 `model.endpoint`）、自訂 body、語音與影像生成模型、內建型錄（REQ-325）。

# 變更紀錄
- 2026-12-24：新增 FR-323-41 User-Agent（1b）與 AC-44（SA-368 第二段，PM 裁決）。
- 2026-12-24：依 SA-368 的 OpenCode 對照與 PM 裁決修訂 1a 設定格式：`models` 改為補充資料、`compatibility`、`capabilities`、id 允許 `.`、保留 `#` 與網址變數、逐一解析與不認得的鍵、「已定義」的定義；新增 `headers`（FR-323-40，1b）與 AC-39～43。
- 2026-12-24：初版，第 1 期條文（SA-365）。
- 2026-12-24：OQ-6～OQ-8 寫入裁決；FR-323-24、AC-20 改為與 REQ-034 的預設價一致；FR-323-02 保留 `chatgpt`、`github-copilot`。
- 2026-12-24：依 PM 裁決補專案層 `env` 限制（FR-323-29、30）、子程序的 AC、說明文件（FR-323-31），並新增第 2 批 Responses 條文（FR-323-32～39）。
- 2026-12-31：依 lead 裁決，effort 實作移到 SA-179，本 REQ（SA-365）保留規則不實作（FR-323-20）；FR-323-28 會話恢復「供應商不存在報錯」僅適用於恢復代理沿用原模型，一般恢復用目前設定模型；`/status` 尚未實作，供應商主機與金鑰來源顯示只在 `doctor`；`deniedModels` 僅在 managed 設定生效（FR-323-27、AC-21）。
- 2026-12-31：依 SA-365 交接單「lead 裁決」第 2 點，FR-323-28 寫明「沿用原模型」僅指原 `--agent` 代理已不存在的情況。
