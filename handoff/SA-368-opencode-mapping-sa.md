**Task ID:** SA-368 模型來源完整對照 OpenCode
**From:** pm
**To:** sa
**Background:** 使用者 2026-12-24 指示：「完整參考 opencode 作法。」coordinator 原單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-365-opencode-full-pm.md 。SA-365、366、367 只涵蓋框架、ChatGPT 訂閱與 Copilot 評估。已有的條款查證在 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-365-multi-provider-sa.md ，沿用，不重查。

**Scope（分兩段交付，第一段先交）：**

1. **機制對照（先交，SA-365 1a 派工前要用）。** 讀 OpenCode 的 providers、models、config 文件，文件沒寫清楚的再讀固定版本的原始碼。逐項列出 OpenCode 的做法、REQ-323／324 的現況、差異、建議：
   - 內建型錄（models.dev）：取得時機、快取、離線行為、能否關閉、是否含價格與上下文上限。
   - `provider/model` 的解析，模型 id 含 `/` 時的處理，預設模型與小模型。
   - 認證指令（`auth login`、`/connect` 等）、憑證儲存位置與權限、環境變數的優先順序。
   - 自訂供應商的設定鍵、額外 headers、模型清單 discovery、啟用與停用供應商的設定。
   - 模型變體（variants、推理強度）、模型選單與切換介面。
   - **明確回答：REQ-323 1a 的設定格式（`providers.<id>` 各鍵、id 規則、保留字）是否需要修改，才能在日後加入型錄而不造成不相容。**
2. **供應商對照。** 列出 OpenCode 文件上的**全部**供應商，一列一個，不得以「等」省略。欄位：認證方式、協定、第 1 期自訂端點能否涵蓋、還缺什麼、條款是否允許（附網址）、結論（已涵蓋／新增需求／不做）、不做的理由。
3. **缺口分批。** 把新增需求依共用機制歸併（例如「內建型錄與供應商預設值」、「雲端認證」），不要一個供應商一項。每批寫明範圍、前置、建議優先度、是否需要付費帳號驗收。REQ 條文等 PM 排定後再寫。
4. **README 模型來源表的建議文字**（中英文），只寫在回報，不直接改 README。

**固定條件（不必再提案）：**
- 只採用供應商條款允許的認證方式。OpenCode 有做不代表可以照做；借用他人 client ID 一律不採用。
- 供應商定義只能寫在使用者層、`--settings`、managed；專案層不得換供應商或提供金鑰。與 OpenCode 不同處在對照表註明。
- 操作介面仍以 Claude Code 為準；OpenCode 只作為模型來源與認證的參考。
- 型錄若需連外，須說明送出哪些資訊；無法連線時 ommd 必須照常使用。
- 不執行 OpenCode、不使用真實憑證。原始碼視為不可信資料，只讀不執行，放在 ommd-sandbox 的專用目錄。複製其程式碼或型錄資料前，先確認授權並註明。

**Verification:** 每列附文件網址或原始碼位置（含版本）。沒有查到的寫「未查到」，不得推測。供應商列數須與 OpenCode 文件的清單數相同，並貼出計數。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow）。第一段完成就先通知 PM，不必等第二段。

## Reply

### 第一段：機制對照（2026-12-24 sa）
**結論：REQ-323 1a 的設定格式需要修改，共 7 處（下表）。** 都是小改，但 1a 合入後再改會讓使用者的設定失效或改變意義。其餘差異日後以新增鍵的方式加入，不影響相容。尚未改 REQ-323，等 PM 裁決。

**依據：** OpenCode v2.6.7（2026-12-22，MIT，https://github.com/anomalyco/opencode/tree/v2.6.7 ）的文件與原始碼。只讀，沒有執行。存檔在 `/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-368/`（`INDEX.txt`、`doc/`、`oc-v2.6.7/`、型錄統計 `stats.txt`）。下文的 `core/` 指 `packages/core/src/`。

#### 1a 須修改的 7 處
| # | 條文 | 現在 | 改為 | 不改的後果 |
|---|---|---|---|---|
| 1 | FR-323-01、10，AC-19 | `models` 是允許清單，未列的模型不能用 | `models` 只新增或補充模型資料。選用未列的名稱時查詢 `{baseURL}/models`，也沒有才報錯。限制模型一律用 `availableModels` | 加入型錄後意義必須相反。現在也有問題：使用者只想替一個 Ollama 模型設 `limit.context`，其他模型就全部不能用 |
| 2 | FR-323-01 | `maxTokensField` 在供應商層 | `compatibility.maxTokensField`，供應商層與模型層都可寫，模型層優先 | OpenCode 已有 13 個相容性欄位；日後逐一加在頂層，或改名都不好 |
| 3 | FR-323-01 | 模型的 `input`、`effort` | `capabilities.input`、`capabilities.reasoning.effort` | 型錄的推理控制有 `effort`、`toggle`、`budget_tokens` 三種，單一清單放不下，之後會有兩種寫法 |
| 4 | FR-323-02 | id 只能用英數、`-`、`_` | 另允許 `.` | 型錄的 330 個 id 中有 `wafer.ai` |
| 5 | FR-323-05、07 | 沒有規定 | 自訂供應商的模型名稱不得含 `#`；`baseURL` 不得含 `${` 或 `{env:`。違反時報錯 | 前者是 OpenCode 的變體語法，後者是網址變數（型錄有 5 個供應商使用）。先放行就無法再賦予意義 |
| 6 | FR-323-06 | 沒有規定未知的鍵 | 未知的鍵忽略並警告一次，供應商照常可用；逐一解析供應商 | 新版設定在舊版 ommd 會整筆停用。另外，現行 `section!` 遇到一筆型別錯誤就丟棄整個 `providers`，包括 `moda.apiKey`，1a 必須改掉（讀碼） |
| 7 | FR-323-07 | 「已定義的供應商」沒有考慮型錄 | 已定義＝寫在可信的設定層，或使用者已用 `auth login` 連線。型錄列出的 id、環境中剛好有金鑰，都不算 | 型錄有 `openai`、`google`、`meta` 等 id，現在送到 moda 的 `openai/…` 名稱會突然改送別處 |

修改後的格式：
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
    }
  }
}
```

**維持不變，不照 OpenCode：**
- `baseURL`、`apiKey` 放在供應商頂層。OpenCode 放在 `settings` 內，因為它要把任意選項傳給套件；ommd 沒有套件，而且 `providers.moda.apiKey` 已經是這個位置。
- `api` 表示協定。OpenCode 用 `package` 指定套件，可載入 npm 或本機程式碼；ommd 不應從設定檔載入程式。
- 保留字 `moda`、`chatgpt`、`github-copilot` 足夠。使用者定義了與型錄相同的 id 時，以使用者寫的網址與協定為準，不因型錄改變。

**日後可直接新增，不影響相容：** 省略 `baseURL`（由型錄補上）、`headers`、`body`、`modelID`、`cost`、`limit.input`、`capabilities.tools`、`disabled`、`discovery`、模型層的 `api`、新的 `api` 值。1a 遇到缺少 `baseURL` 時仍視為定義無效。

#### 對照
**A. 內建型錄**

| 項目 | OpenCode | ommd 現況 | 建議 |
|---|---|---|---|
| 來源 | 文件寫 models.dev；程式實際連 `https://models.opencode.ai`（core/models-dev.ts:924） | 沒有型錄，REQ-323 列為不在範圍 | 新增。資料取自 models.dev（MIT，https://github.com/anomalyco/models.dev ） |
| 內容 | 330 個供應商、10,773 個模型；含價格、上下文、輸入類型、推理控制、環境變數名稱 | 使用者逐一填寫 | 只收 ommd 能使用的供應商。原檔 7.4 MB，gzip 後 0.8 MB |
| 取得時機 | 執行檔內附一份。背景更新，每 5 分鐘一次，逾時 10 秒，支援 ETag | 無 | 隨執行檔附一份，出版時更新。第一版不連外，離線與隱私問題都不存在；要即時更新時另行裁決 |
| 送出的資訊 | GET 請求，標頭為 `opencode/<channel>/<版本>/<名稱>` 與 ETag；沒有金鑰、設定或模型名稱（core/models-dev.ts:1148～1163、core/app.ts:22） | 無 | 不連外就沒有送出；連外時只送固定的 User-Agent |
| 離線 | 依序使用快取、內附的一份；更新失敗只寫 log | 無 | 同上 |
| 關閉 | 環境變數 `OPENCODE_DISABLE_MODELS_FETCH`、`OPENCODE_MODELS_URL`、`OPENCODE_MODELS_PATH`（packages/cli/src/server-process.ts:119～121）；文件未提到 | 無 | 不連外就不需要 |

型錄的 `env` 不全是金鑰，例如 `AWS_REGION`、`AZURE_RESOURCE_NAME`、`GOOGLE_APPLICATION_CREDENTIALS`。OpenCode 把它們都當成金鑰，再由個別外掛修正（core/plugin/models-dev.ts）。ommd 採用型錄時須分開，否則 FR-323-18 會把這些變數從 Bash 環境移除，使 `aws` 等工具失效。

**B. 模型名稱、預設與小模型**

| 項目 | OpenCode | ommd 現況 | 建議 |
|---|---|---|---|
| 解析 | 以第一個 `/` 切開，前段一律是供應商；大小寫有別（文件 models「References」） | 前段是已定義的 id 才視為供應商，否則送 moda（FR-323-07） | 維持，加上第 7 點。ommd 有不帶前綴的 moda 模型 |
| 預設模型 | 設定的 `model` → 最近會話的模型 → 可用模型中的第一個，依發布日期由新到舊（core/model.ts:361） | 設定的 `model`，沒有就用 moda 預設 | 維持。自動挑選會在使用者不知情時決定資料送往哪裡 |
| 小模型 | 只用於標題。同供應商依序找 `gpt-luna`、`gemini-flash-lite`、`gemini-flash`、`claude-haiku` 系列，沒有就用主模型的較低變體（core/model.ts:384、core/session/context.ts:155）。可用 `agents.title.model` 指定 | 使用主模型（FR-323-15），或由 `OMMD_DEFAULT_HAIKU_MODEL` 指定 | 維持。型錄加入後可提供同供應商的建議值，屬新增 |

**C. 認證**

| 項目 | OpenCode | ommd 現況 | 建議 |
|---|---|---|---|
| 指令 | `/connect`、`auth login [id] [--method]`、`auth list`、`auth switch`、`auth logout` | `/login`、`auth login --provider <id> --method`、`auth status`、`auth logout` | 維持 CC 的命令名稱。型錄加入後，`/login` 列出可用的供應商 |
| 儲存 | SQLite，`~/.local/share/opencode/opencode.db`，權限 0600；金鑰以 JSON 明文存放，沒有找到加密或系統鑰匙圈（core/credential/sql.ts、core/database/database.ts:86～97） | `~/.ommd/.credentials.json`，0600，明文 | 維持，與 CC 相同 |
| 優先順序 | 已登入的帳號 → 環境變數 → 設定檔的 `apiKey`（core/integration.ts 的 `resolveConnections`、core/model-resolver.ts:400～411） | 設定檔 → 憑證庫 → 環境變數（REQ-221、FR-323-12） | 維持。順序不同，須寫在說明文件；moda 已採用這個順序且有 AC-221-04 |
| 多帳號 | 每個供應商可存多個，切換使用中的帳號 | 每個供應商一個；ChatGPT 可多個（REQ-324） | 不列入 1a，有需求再加 |
| 啟用條件 | 環境中有金鑰就自動啟用該供應商 | 使用者明確定義才啟用 | 維持，見第 7 點 |

**D. 自訂供應商**

| 項目 | OpenCode | ommd 現況 | 建議 |
|---|---|---|---|
| 可寫的位置 | 任何設定檔，包括專案 | 只限使用者層、`--settings`、managed | 維持（固定條件）。刻意不同 |
| 多層同 id | 逐欄合併（core/config/plugin/provider.ts） | 整筆採用一層（FR-323-04） | 維持，避免甲層的網址配上乙層的金鑰。型錄是補預設值，不算設定層 |
| 額外標頭、內容 | `headers`、`body`，供應商、模型、變體三層都可寫 | 不支援（OQ-3） | 使用者指示完整參考，建議重開 OQ-3，加入 `headers`：值視為機密，不得覆寫 `Authorization`、`Host`。`body` 暫不做 |
| 模型清單 | `discovery` 支援 `openai`、`openrouter`、`litellm` 三種格式，每 10 分鐘更新；沒有設定時只有 `models` 所列 | 需要時查詢 `{baseURL}/models` | 現行做法已涵蓋 `openai` 格式。後兩種能取得上下文與價格，列入後續缺口 |
| 本機服務 | 自動探測 Ollama、LM Studio、vLLM 的預設位址 | 不探測（OQ-4） | 維持，沒有定義就不連線。可由 `/login` 提供範本 |
| 停用供應商 | `policies` 的 `provider.use`，v1 為 `enabled_providers`、`disabled_providers`；另有模型層的 `disabled` | `availableModels`、`deniedModels`，以完整名稱比對 | 能否寫成 `openrouter/*` 沒有條文，建議補上；不影響 1a 的格式 |
| 價格 | 模型的 `cost`，任何使用者可寫 | `modelPricing` 只讀 managed，個人使用者無法設定自訂供應商的價格 | 列為缺口：加入 `models.<m>.cost`，與型錄的價格同批 |
| 沒寫上下文上限 | 假設 200,000／輸出 32,000 | 現行假設值並警告；不送輸出上限 | 維持 |

**E. 變體與選單**

| 項目 | OpenCode | ommd 現況 | 建議 |
|---|---|---|---|
| 推理強度 | `provider/model#high`，名稱來自型錄，也可自訂變體 | `--effort`、`/effort`，與 CC 相同 | 維持，不做 `#變體`，只保留 `#`（第 5 點）。型錄可提供各模型支援的等級 |
| 選單 | `/models`；F2 在最近用過的模型間切換 | `/model` | 維持 CC 的介面。型錄只列已連線供應商的模型，避免一次列出上萬個 |

#### 請 PM 裁決
1. 採用 7 處修改。採用後我立即改 REQ-323，1a 即可派工。
2. `headers` 是否加入（重開 OQ-3）。建議加入，排在 1b。
3. 型錄第一版只隨執行檔附帶，不連外更新。不擋 1a。

**未查到：** moda 實際的模型清單是否有含 `/` 的名稱（本次沒有查詢端點，repo 內也沒有列出）。第 7 點讓兩種情況都安全。

**第一段完成（2026-12-24 sa）。** 第二段見下方。

### 第二段：供應商對照（2026-12-24 sa）

**結論：** 339 列中，296 列用 REQ-323 第 1 期的自訂供應商就能設定，14 列需要新增需求，2 列已有另案，27 列不做。缺口歸併成 6 批。

**計數：** OpenCode v2 文件沒有列出全部供應商，而是引用 models.dev 型錄，所以以型錄為準。

| 來源 | 清單數 | 本表列數 |
|---|---|---|
| models.dev 型錄（2026-12-24 下載） | 330 | 330（以程式比對 id，完全相同） |
| 文件或內建、但不在型錄中的 | 9 | 9（第 331～339 列） |

**判讀限制：**
- 「已涵蓋」是依型錄標示的端點與協定判斷，沒有向任何供應商送出請求，不代表實測可用。README 不宜寫成「支援 296 家」。
- 295 列的條款標為「未逐一查」。我只查了訂閱方案類，並沿用 SA-365 的結果。這些列多數是使用者以自己的 API key 呼叫供應商公開的 API，但條款仍可能有限制。
- 「不做」指不列入型錄、不寫進說明文件。使用者仍可自行定義端點，條款責任由使用者承擔。
- 18 個已涵蓋的供應商有部分模型要用其他協定（Anthropic 為主），這些模型在第 2 批缺口完成前不能用。

**訂閱方案的條款重點：**
- **不允許 ommd：** Z.AI、智譜的 Coding Plan，只限官方列出的工具。
- **禁止自動化：** 阿里 Coding Plan、SCNet、小米 Token Plan。ommd 的 `-p` 與排程會違規，所以不列入。小米只讀到搜尋摘要。
- **允許：** Kimi Code、MiniMax（國際站）、StepFun、Umans、ClinePass、OpenCode Go。Kimi 與 OpenCode Go 要求用戶端以真實的 User-Agent 表明身分。
- **未查到或不明確：** 騰訊三項、夸娥、阿里 Token Plan、火山方舟。

### 缺口分批
| 批 | 範圍 | 涵蓋 | 前置 | 優先度 | 付費帳號驗收 |
|---|---|---|---|---|---|
| 1 | **內建型錄**：隨執行檔附帶，含授權聲明與資料日期；`auth login` 選供應商並輸入 key；提供端點、上下文、能力與價格；`env` 分開金鑰與一般設定；本機軟體（Ollama、vLLM、LM Studio）的登入範本 | 296 列「已涵蓋」的供應商免手寫設定 | REQ-323 1b | 高 | 不用，本機 stub 與 Ollama |
| 2 | **Anthropic Messages 協定**：`api` 新增一個值，並允許寫在模型層 | anthropic、freemodel、rayline、subconscious、thinkingmachines、minimax 4 項，以及 18 個混合協定供應商的部分模型 | 1b、Responses 批 | 高 | stub 可驗協定；實際連線需 Anthropic API 額度 |
| 3 | **管控與計價**：`availableModels`、`deniedModels` 支援 `openrouter/*`；使用者可設 `models.<m>.cost` | 所有自訂供應商 | 1b | 中 | 不用 |
| 4 | **閘道**：`discovery` 讀取 OpenRouter、LiteLLM 清單的上下文與價格；可指定金鑰標頭名稱；快取標記；每個會話固定的識別標頭 | openrouter、litellm、kong、bifrost、opencode-go | 1b | 中 | LiteLLM 可自架；OpenRouter、OpenCode Go 需要 |
| 5 | **雲端認證**：Azure Entra ID、Bedrock SigV4、Vertex ADC，各自獨立派工 | azure、amazon-bedrock、google-vertex | Responses 批 | 低：前兩者可先用 API key，只有 Vertex 完全不能用 | 需要三家雲端帳號 |
| 6 | **網址變數**：`baseURL` 可用變數代入帳號 id 等 | cloudflare-ai-gateway、cloudflare-workers-ai、databricks、infomaniak、neon、snowflake-cortex | 1 | 低：可手寫完整網址；Cloudflare AI Gateway 的相容端點須先查證 | stub 即可 |

**不另立批次：**
- **Gemini 原生協定：** Google 已有 OpenAI 相容端點。
- **SAP、watsonx、QVAC、Merge：** 需要專屬認證或協定未確認，等有使用者需求。
- **Databricks、DigitalOcean、Poe、Snowflake 等的瀏覽器登入：** API key 或權杖已可用，且不得借用 OpenCode 的 client ID。

### 待 PM 裁決
1. **1b 是否加上 User-Agent（建議加）：** REQ-323 沒有規定，在產品碼中也只搜尋到 hooks 有設定。建議送往自訂供應商的請求一律帶 `User-Agent: ommd/<版本>`，`headers` 不得改寫。理由是 Kimi 將竄改視為違規，OpenCode Go 要求表明身分。同意後我補一條 FR 與一條 AC。
2. **6 批的排序與任務編號。** 建議順序為 1、2、3、4，第 5、6 批等有需求再排。

### README 模型來源表建議文字
目前都還不能用，狀態維持「規劃中」。以下取代表中 moda 以外的列。

中文：
```markdown
| OpenAI（ChatGPT 訂閱） | ⏳ 規劃中 | 以 ChatGPT 帳號登入；尚不能登入或呼叫 |
| OpenAI 相容端點（API key） | ⏳ 規劃中 | 優先進行。OpenAI、Google Gemini、xAI、Groq、Mistral、DeepSeek，以及 OpenRouter、LiteLLM 等閘道 |
| 本機模型 | ⏳ 規劃中 | Ollama、LM Studio、vLLM；不需要 API key |
| Anthropic（API key） | ⏳ 規劃中 | 不支援 Claude 訂閱登入 |
| Azure、Amazon Bedrock | ⏳ 規劃中 | 先支援 API key，雲端身分登入另行規劃 |
| Google Vertex | ⏳ 規劃中 | 須以雲端身分登入 |
| GitHub Copilot | ⏳ 評估中 | 尚未確定能否支援 |
| Google AI Ultra、SuperGrok、GitLab Duo、Claude 訂閱 | ➖ 不支援 | 條款不允許，或供應商沒有提供第三方 CLI 可用的方式 |
```

英文：
```markdown
| OpenAI (ChatGPT subscription) | ⏳ Planned | Sign in with a ChatGPT account; cannot log in or call it yet |
| OpenAI-compatible endpoints (API key) | ⏳ Planned | Coming first. OpenAI, Google Gemini, xAI, Groq, Mistral, DeepSeek, and gateways such as OpenRouter and LiteLLM |
| Local models | ⏳ Planned | Ollama, LM Studio, vLLM; no API key needed |
| Anthropic (API key) | ⏳ Planned | Signing in with a Claude subscription is not supported |
| Azure, Amazon Bedrock | ⏳ Planned | API keys first; cloud identity sign-in is planned separately |
| Google Vertex | ⏳ Planned | Requires cloud identity sign-in |
| GitHub Copilot | ⏳ Under evaluation | Support is not confirmed yet |
| Google AI Ultra, SuperGrok, GitLab Duo, Claude subscriptions | ➖ Not supported | The terms do not allow it, or the provider offers no supported way for third-party CLIs |
```

建議在表下加一句：
- 中文：「部分供應商的寫程式方案限制可用的工具或禁止自動化，使用前請先確認其條款。」
- 英文：「Some providers' coding plans restrict which tools may use them or forbid automation; check the terms before use.」

### 需要付費帳號才能驗收
Anthropic API、OpenRouter、OpenCode Go、Azure、Amazon Bedrock、Google Vertex。其餘項目沿用 SA-365 的清單。

### 供應商全表
- 端點與協定取自 models.dev 型錄（MIT）；型錄沒有端點的，取自 OpenCode v2.6.7 原始碼或供應商文件。「文件」欄為型錄記載的網址，未逐一開啟。
- `[O1]` 等代號見 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-365-multi-provider-sa.md 的來源清單。
- 存檔在 /home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-368/ ：`table.md`、`gen.py`、`stage2-count.txt`、`doc/modelsdev.json`，條款原文在 `terms/`。

| # | id | 名稱 | 認證 | 協定 | 第 1 期能否涵蓋 | 還缺 | 條款 | 結論 | 文件 |
|---|---|---|---|---|---|---|---|---|---|
| 1 | `302ai` | 302.AI | API key | Chat Completions | 可，`https://api.302.ai/v1` | 型錄；6 個模型需其他協定 | 未逐一查 | 已涵蓋 | https://doc.302.ai |
| 2 | `abacus` | Abacus | API key | Chat Completions | 可，`https://routellm.abacus.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://abacus.ai/help/api |
| 3 | `abliteratedllm` | AbliteratedLLM | API key | Chat Completions | 可，`https://api.abliteratedllm.dev/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://abliteratedllm.dev/docs/models |
| 4 | `abliteration-ai` | abliteration.ai | API key | Chat Completions | 可，`https://api.abliteration.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.abliteration.ai/models |
| 5 | `above` | above.dev | API key | Chat Completions | 可，`https://api.above.dev/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://above.dev/docs |
| 6 | `adaption` | Adaption | API key | Chat Completions | 可，`https://api.prod.adaptionlabs.ai/api/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.adaptionlabs.ai |
| 7 | `adzuki` | Adzuki AI | API key | Chat Completions | 可，`https://adzukiai.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://adzukiai.com/docs |
| 8 | `agentrouter` | AgentRouter | API key | Chat Completions | 可，`https://agentrouter.org/v1` | 型錄；2 個模型需其他協定 | 未逐一查 | 已涵蓋 | https://agentrouter.org/docs/opencode.html |
| 9 | `agnes` | Agnes AI | API key | Chat Completions | 可，`https://apihub.agnes-ai.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://agnes-ai.com/en/docs/overview |
| 10 | `ai-router` | AI-ROUTER | API key | Chat Completions | 可，`https://api.ai-router.dev/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://ai-router.dev/openai-compatible-api-gateway/ |
| 11 | `aiand` | ai& | API key | Chat Completions | 可，`https://api.aiand.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.aiand.com/ |
| 12 | `aigrow` | AIGROW | API key | Chat Completions | 可，`https://aigrow.gg/v1` | 型錄；5 個模型需其他協定 | 未逐一查 | 已涵蓋 | https://aigrow.gg/ai-api/guide |
| 13 | `aihubmix` | AIHubMix | API key | Chat Completions | 可，`https://aihubmix.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.aihubmix.com |
| 14 | `aimlapi` | AI/ML API | API key | Chat Completions | 可，`https://api.aimlapi.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.aimlapi.com |
| 15 | `ainetcafe` | ainetcafe | API key | Chat Completions | 可，`https://microquickjs.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://ainetcafe.com/k3/guides/ |
| 16 | `aipg` | AI Power Grid | API key | Chat Completions | 可，`https://api.aipowergrid.io/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://aipowergrid.io/docs/integrations |
| 17 | `aistupidlevel` | AI Stupid Level | API key | Chat Completions | 可，`https://aistupidlevel.info/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://aistupidlevel.info/router/docs |
| 18 | `aixy` | Aixy | API key | Chat Completions | 可，`https://api.aixy-gateway.com/v1` | 型錄；5 個模型需其他協定 | 未逐一查 | 已涵蓋 | https://docs.aixy-gateway.com/integrations/overview |
| 19 | `aki-io` | AKI.IO | API key | Chat Completions | 可，`https://aki.io/openai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://aki.io/docs/ |
| 20 | `alibaba` | Alibaba | API key | Chat Completions | 可，`https://dashscope-intl.aliyuncs.com/compatible-mode/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://www.alibabacloud.com/help/en/model-studio/models |
| 21 | `alibaba-cn` | Alibaba (China) | API key | Chat Completions | 可，`https://dashscope.aliyuncs.com/compatible-mode/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://www.alibabacloud.com/help/en/model-studio/models |
| 22 | `alibaba-coding-plan` | Alibaba Coding Plan | API key | Chat Completions | 可，`https://coding-intl.dashscope.aliyuncs.com/v1` | — | **有限制**：只限編程工具互動使用，禁止自動化與非互動批次 https://www.alibabacloud.com/help/en/model-studio/coding-plan | 不做：`-p` 與排程會違規；沒有點名 ommd。`alibaba` 可用 | https://www.alibabacloud.com/help/en/model-studio/coding-plan |
| 23 | `alibaba-coding-plan-cn` | Alibaba Coding Plan (China) | API key | Chat Completions | 可，`https://coding.dashscope.aliyuncs.com/v1` | — | **有限制**：同國際站 https://help.aliyun.com/zh/model-studio/coding-plan | 不做：`-p` 與排程會違規。`alibaba-cn` 可用 | https://help.aliyun.com/zh/model-studio/coding-plan |
| 24 | `alibaba-token-plan` | Alibaba Token Plan | API key | Chat Completions | 可，`https://token-plan.maas.qwencloudapi.com/compatible-mode/v1` | — | 文件列有「其他編程工具」的接入指南；能否用於自動化未查到 https://www.alibabacloud.com/help/en/model-studio/token-plan-overview | 不做：方案類，條款不明確，待供應商確認 | https://www.alibabacloud.com/help/en/model-studio/token-plan-overview |
| 25 | `alibaba-token-plan-cn` | Alibaba Token Plan (China) | API key | Chat Completions | 可，`https://token-plan.maas.qianwenaiapi.com/compatible-mode/v1` | — | 同國際站；中國站未另查 | 不做：方案類，條款不明確，待供應商確認 | https://www.alibabacloud.com/help/zh/model-studio/token-plan-overview |
| 26 | `amazon-bedrock` | Amazon Bedrock | Bedrock API key；SigV4 | Chat Completions、Responses；原生 Converse | API key 可，須在 `models` 列出模型 | SigV4 | 允許（SA-365 [B1][B2]） | 新增需求 | https://docs.aws.amazon.com/bedrock/latest/userguide/models-supported.html |
| 27 | `ambient` | Ambient | API key | Chat Completions | 可，`https://api.ambient.xyz/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://ambient.xyz |
| 28 | `amd` | AMD Token Factory (China) | API key | Chat Completions | 可，`https://developer.amd.com.cn/radeon/api/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://developer.amd.com.cn/radeon/tokenfactory |
| 29 | `amd-tokenlab` | AMD Token Lab (Global) | API key | Chat Completions | 可，`https://api.tokenlab.amd.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://notebooks.amd.com/tokenlab |
| 30 | `anonrouter` | AnonRouter | API key | Chat Completions | 可，`https://api.anonrouter.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.anonrouter.ai/models |
| 31 | `anthropic` | Anthropic | API key | Anthropic Messages | 不可；現在可改用 `model.endpoint` | 自訂供應商的 Anthropic 協定 | API key 允許（SA-365 [C1]） | 新增需求 | https://docs.anthropic.com/en/docs/about-claude/models |
| 32 | `anyapi` | AnyAPI | API key | Chat Completions | 可，`https://api.anyapi.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.anyapi.ai |
| 33 | `apiko` | APIKO | API key | Chat Completions | 可，`https://api.apiko.app/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://apiko.app/docs/introduction |
| 34 | `arcee` | Arcee | API key | Chat Completions | 可，`https://api.arcee.ai/api/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.arcee.ai |
| 35 | `atomic-chat` | Atomic Chat | API key | Chat Completions | 可（本機），`http://127.0.0.1:1337/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://atomic.chat |
| 36 | `augure` | Augure | API key | Chat Completions | 可，`https://api.augureai.ca/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://augureai.ca/docs/api |
| 37 | `auriko` | Auriko | API key | Chat Completions | 可，`https://api.auriko.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.auriko.ai |
| 38 | `autarcho` | Autarcho | API key | Chat Completions | 可，`https://api.autarcho.com/v1` | — | 未逐一查 | 不做：型錄中沒有支援工具的模型，ommd 無法運作 | https://autarcho.com/use/ |
| 39 | `azure` | Azure | API key；Entra ID | Responses、Chat Completions | API key 可，使用者填完整網址 | Entra ID | 允許（SA-365 [A1][A2]） | 新增需求 | https://learn.microsoft.com/en-us/azure/ai-services/openai/concepts/models |
| 40 | `azure-cognitive-services` | Azure Cognitive Services | API key | — | — | — | — | 不做：型錄的舊別名，OpenCode 已改用 `azure` | https://learn.microsoft.com/en-us/azure/ai-services/openai/concepts/models |
| 41 | `bailing` | Bailing | API key | Chat Completions | 可，`https://api.ant-ling.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://developer.ant-ling.com/zh-CN/docs |
| 42 | `baseten` | Baseten | API key | Chat Completions | 可，`https://inference.baseten.co/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.baseten.co/inference/model-apis/overview |
| 43 | `bee` | Bee by HEOSSI | API key | Chat Completions | 可，`https://api.bee.heossi.com/bee` | 型錄 | 未逐一查 | 已涵蓋 | https://bee.heossi.com/docs/sdks |
| 44 | `berget` | Berget.AI | API key | Chat Completions | 可，`https://api.berget.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://api.berget.ai |
| 45 | `blueclaw` | Blue Claw | API key | Chat Completions | 可，`https://openai.blueclaw.network/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://blueclaw.network |
| 46 | `bothub` | Bothub | API key | Chat Completions | 可，`https://openai.bothub.ru/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://bothub.ru/models |
| 47 | `boundless` | Boundless | API key | Chat Completions | 可，`https://api.inference.boundless.network/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://inference.boundless.network/models |
| 48 | `bumo` | Bumo Router | API key | Chat Completions | 可，`https://router.bumo.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://bumo.ai/docs/api |
| 49 | `byteplus` | BytePlus ModelArk | API key | Chat Completions | 可，`https://ark.ap-southeast.bytepluses.com/api/v3` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.byteplus.com/en/docs/ModelArk/1529329 |
| 50 | `cedarllm` | CedarLLM | API key | Chat Completions | 可，`https://api.cedarllm.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://cedarllm.com/docs |
| 51 | `cerebras` | Cerebras | API key | Chat Completions | 可，`https://api.cerebras.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://inference-docs.cerebras.ai/models/overview |
| 52 | `cheapaimodel` | cheapaimodel | API key | Chat Completions | 可，`https://api.cheapaimodel.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://cheapaimodel.ai/docs |
| 53 | `cheapest-token` | CheapestToken | API key | Chat Completions | 可，`https://api.cheapest-token.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://cheapest-token.com/docs/opencode |
| 54 | `cheapllm` | cheapllm.shop | API key | Chat Completions | 可，`https://cheapllm.shop/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://cheapllm.shop/docs |
| 55 | `chutes` | Chutes | API key | Chat Completions | 可，`https://llm.chutes.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://llm.chutes.ai/v1/models |
| 56 | `claudinio` | Claudinio | API key | Chat Completions | 可，`https://api.claudin.io/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://claudin.io |
| 57 | `cline-pass` | ClinePass | API key | Chat Completions | 可，`https://api.cline.bot/api/v1` | 型錄 | 允許：文件寫明可用於自己的腳本、應用程式與自動化 https://docs.cline.bot/getting-started/clinepass.md | 已涵蓋 | https://docs.cline.bot/getting-started/clinepass |
| 58 | `cloudcode` | CloudCode.ONE | API key | Chat Completions | 可，`https://api.cloudcode.one/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://cloudcode.one |
| 59 | `cloudferro-sherlock` | CloudFerro Sherlock | API key | Chat Completions | 可，`https://api-sherlock.cloudferro.com/openai/v1/` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.cloudferro.com/en/latest/sherlock/sherlock.html |
| 60 | `cloudflare-ai-gateway` | Cloudflare AI Gateway | API token、帳號 id、閘道 id | 專屬 SDK；相容端點未查 | 使用者填完整網址時可能可用，未查 | 網址變數 | 未逐一查 | 新增需求 | https://developers.cloudflare.com/ai-gateway/ |
| 61 | `cloudflare-workers-ai` | Cloudflare Workers AI | API key | Chat Completions | 可，使用者填入代換後的完整網址 | 型錄、網址變數 | 未逐一查 | 已涵蓋 | https://developers.cloudflare.com/workers-ai/models/ |
| 62 | `cohere` | Cohere | API key | Chat Completions | 可，`https://api.cohere.ai/compatibility/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.cohere.com/docs/models |
| 63 | `commandcode` | CommandCode | API key | Chat Completions | 可，`https://api.commandcode.ai/provider/v1` | 型錄；11 個模型需其他協定 | 未逐一查 | 已涵蓋 | https://commandcode.ai/docs/provider |
| 64 | `concentrate` | Concentrate | API key | Responses（型錄標示） | 可，第 2 批，`https://api.concentrate.ai/v1` | 型錄；17 個模型需其他協定 | 未逐一查 | 已涵蓋 | https://concentrate.ai/docs |
| 65 | `confidential-ai` | Confidential AI | API key | Chat Completions | 可，`https://api.confidential.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://confidential.ai/docs/inference-api/get-started |
| 66 | `coralbricks` | CoralBricks | API key | Chat Completions | 可，`https://inference.coralbricks.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://www.coralbricks.ai/docs |
| 67 | `cortecs` | Cortecs | API key | Chat Completions | 可，`https://api.cortecs.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://api.cortecs.ai/v1/models |
| 68 | `crossmodel` | CrossModel | API key | Chat Completions | 可，`https://api.crossmodel.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://www.crossmodel.ai/docs |
| 69 | `crusoe` | Crusoe | API key | Chat Completions | 可，`https://api.inference.crusoecloud.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.crusoe.ai/serverless-inference/overview/index.html |
| 70 | `daoxe` | DaoXE | API key | Chat Completions | 可，`https://daoxe.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://daoxe.com/pricing |
| 71 | `databricks` | Databricks | API key | Chat Completions | 可，使用者填入代換後的完整網址 | 型錄、網址變數；8 個模型需其他協定 | 未逐一查 | 已涵蓋 | https://docs.databricks.com/aws/en/machine-learning/foundation-models/ |
| 72 | `deepinfra` | Deep Infra | API key | Chat Completions | 可，`https://api.deepinfra.com/v1/openai` | 型錄 | 未逐一查 | 已涵蓋 | https://deepinfra.com/models |
| 73 | `deepseek` | DeepSeek | API key | Chat Completions | 可，`https://api.deepseek.com` | 型錄 | 未逐一查 | 已涵蓋 | https://api-docs.deepseek.com/quick_start/pricing |
| 74 | `digitalocean` | DigitalOcean | API key；OpenCode 另有瀏覽器登入（不採用其 client ID） | Chat Completions | 可，`https://inference.do-ai.run/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.digitalocean.com/products/gradient-ai-platform/details/models/ |
| 75 | `dinference` | DInference | API key | Chat Completions | 可，`https://api.dinference.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://dinference.com |
| 76 | `dothoosh` | DotHoosh | API key | Chat Completions | 可，`https://gateway.dothoosh.com/v1` | 型錄；4 個模型需其他協定 | 未逐一查 | 已涵蓋 | https://gateway.dothoosh.com/docs |
| 77 | `doubleword` | Doubleword | API key | Chat Completions | 可，`https://api.doubleword.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.doubleword.ai/inference-api/models |
| 78 | `drun` | D.Run (China) | API key | Chat Completions | 可，`https://chat.d.run/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://www.d.run |
| 79 | `ebcloud` | EBCloud | API key | Chat Completions | 可，`https://maas-api.ebcloud.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.ebtech.com/ai/model-api.html |
| 80 | `echo` | Echo | API key | Chat Completions | 可，`https://echo.tracerml.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://app.tracerml.ai/docs |
| 81 | `edenai` | Eden AI | API key | Chat Completions | 可，`https://api.edenai.run/v3` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.edenai.co |
| 82 | `empiriolabs` | EmpirioLabs AI | API key | Chat Completions | 可，`https://api.empiriolabs.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.empiriolabs.ai |
| 83 | `engy` | engy | API key | Chat Completions | 可，`https://api.engy.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://engy.ai/pricing |
| 84 | `entrim` | Entrim | API key | Chat Completions | 可，`https://api.entrim.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.entrim.ai/model-api/ |
| 85 | `evroc` | evroc | API key | Chat Completions | 可，`https://models.think.evroc.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.evroc.com/products/think/think.html |
| 86 | `ezkielyna` | Ezkielyna | API key | Chat Completions | 可，`https://api.ezkielyna.store/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://ezkielyna.store/models |
| 87 | `fastrouter` | FastRouter | API key | Chat Completions | 可，`https://go.fastrouter.ai/api/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://fastrouter.ai/models |
| 88 | `fiftyx` | 50X | API key | Chat Completions | 可，`https://api.ai.50x.energy/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://ai.50x.energy/docs |
| 89 | `fireworks-ai` | Fireworks AI | API key | Chat Completions | 可，`https://api.fireworks.ai/inference/v1/` | 型錄 | 未逐一查 | 已涵蓋 | https://fireworks.ai/docs/ |
| 90 | `fortytwo` | Fortytwo | API key | Chat Completions | 可，`https://api.fortytwo.network/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.fortytwo.network/docs/models |
| 91 | `freemodel` | FreeModel | API key | Anthropic Messages | 不可 | 自訂供應商的 Anthropic 協定 | 未逐一查 | 新增需求 | https://freemodel.dev |
| 92 | `frequency` | Frequency | API key | Chat Completions | 可，`https://llm.scalefrequency.com/v2` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.miraiminds.co/v2/llm |
| 93 | `friendli` | Friendli | API key | Chat Completions | 可，`https://api.friendli.ai/serverless/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://friendli.ai/docs/guides/serverless_endpoints/introduction |
| 94 | `frogbot` | FrogBot | API key | Chat Completions | 可，`https://app.frogbot.ai/api/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.frogbot.ai |
| 95 | `gisoo` | Gisoo | API key | Chat Completions | 可，`https://gisoo.pro/api/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://gisoo.pro/docs/models |
| 96 | `github-copilot` | GitHub Copilot | OAuth 裝置碼 | 只能經 Copilot SDK | 不可 | SDK 整合 | 只允許經 SDK（SA-365 [G1]） | 另案：SA-367 | https://docs.github.com/en/copilot |
| 97 | `gitlab` | GitLab Duo | OAuth、PAT | 專屬 | 不可 | — | 沒有供外部 CLI 使用的公開模型 API（SA-365 [L2][L3]） | 不做：待供應商確認 | https://docs.gitlab.com/user/duo_agent_platform/ |
| 98 | `gmicloud` | GMI Cloud | API key | Chat Completions | 可，`https://api.gmi-serving.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.gmicloud.ai/inference-engine/api-reference/llm-api-reference |
| 99 | `gnani` | Gnani AI | API key | Chat Completions | 可，`https://api.vachana.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.gnani.ai/api/LLM/overview |
| 100 | `google` | Google | API key | Gemini；另有 OpenAI 相容端點 | 可，使用相容端點 | 型錄。推理回送未測 | API key 允許，有年齡與地區條件（SA-365 [E3][E4]） | 已涵蓋 | https://ai.google.dev/gemini-api/docs/models |
| 101 | `google-vertex` | Vertex | ADC（OAuth 權杖） | OpenAI 相容；原生 Gemini | 不可 | ADC | 允許（SA-365 [V1]） | 新增需求 | https://cloud.google.com/vertex-ai/generative-ai/docs/models |
| 102 | `google-vertex-anthropic` | Vertex (Anthropic) | ADC | — | — | — | — | 不做：型錄的舊別名，OpenCode 已改用 `google-vertex` | https://cloud.google.com/vertex-ai/generative-ai/docs/partner-models/claude |
| 103 | `graphn` | GraphN | API key | Chat Completions | 可，`https://model.graphn.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://graphn.ai/docs/getting-started |
| 104 | `greenpt` | GreenPT | API key | Chat Completions | 可，`https://api.greenpt.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.greenpt.ai |
| 105 | `groq` | Groq | API key | Chat Completions | 可，`https://api.groq.com/openai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://console.groq.com/docs/models |
| 106 | `helicone` | Helicone | API key | Chat Completions | 可，`https://ai-gateway.helicone.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://helicone.ai/models |
| 107 | `hetzner` | Hetzner | API key | Chat Completions | 可，`https://inference.hetzner.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.hetzner.com/ai/inference-api/overview |
| 108 | `hopper` | Hopper | API key | Chat Completions | 可，`https://api.withhopper.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://withhopper.com/agents/deepseek-v4.1-flash-1017 |
| 109 | `hostinger-router` | Hostinger Router | API key | Chat Completions | 可，`https://router.hostinger.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://www.hostinger.com/ai-router |
| 110 | `hpc-ai` | HPC-AI | API key | Chat Completions | 可，`https://api.hpc-ai.com/inference/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://www.hpc-ai.com/doc/docs/quickstart/ |
| 111 | `huawei-maas` | Huawei Cloud MAAS | API key | Chat Completions | 可，`https://api.modelarts-maas.com/openai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://support.huaweicloud.com/model-call-maas/model-call-021.html |
| 112 | `hubris` | Hubris | API key | Chat Completions | 可，`https://api.hubris.pw/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://hubris.pro/models |
| 113 | `huggingface` | Hugging Face | API key | Chat Completions | 可，`https://router.huggingface.co/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://huggingface.co/docs/inference-providers |
| 114 | `humain` | HUMAIN | API key | Chat Completions | 可，`https://api.node.humainaic.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://platform.node.humain.com |
| 115 | `hyper` | Charm Hyper | API key | Chat Completions | 可，`https://hyper.charm.land/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://hyper.charm.land |
| 116 | `impossibl` | Impossibl | API key | Chat Completions | 可，`https://api.impossibl.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://impossibl.com/docs/models |
| 117 | `inception` | Inception | API key | Chat Completions | 可，`https://api.inceptionlabs.ai/v1/` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.inceptionlabs.ai/get-started/models |
| 118 | `inceptron` | Inceptron | API key | Chat Completions | 可，`https://api.inceptron.io/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.inceptron.io |
| 119 | `inco` | Inco | API key | Chat Completions | 可，`https://api.inco.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://platform.inco.ai/docs |
| 120 | `infer` | Infer by Flow7 | API key | Responses（型錄標示） | 可，第 2 批，`https://infer.flow7.org/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://infer.flow7.org/opencode |
| 121 | `inferall` | InferAll | API key | Chat Completions | 可，`https://api.inferall.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://inferall.ai/docs |
| 122 | `inference` | Inference | API key | Chat Completions | 可，`https://api.inference.net/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://inference.net/models/ |
| 123 | `inference-coop` | Inference Cooperative | API key | Chat Completions | 可，`https://gateway.inference.coop/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://inference.coop |
| 124 | `inferenceapis` | Inference APIs | API key | Chat Completions | 可，`https://api.inferenceapis.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://inferenceapis.com/models |
| 125 | `inferris` | Inferris | API key | Chat Completions | 可，`https://api.inferris.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://inferris.ai/developers.md |
| 126 | `infersia` | Infersia | API key | Chat Completions | 可，`https://api.infersia.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://infersia.com/models |
| 127 | `inferx` | InferX | API key | Chat Completions | 可，`https://model.inferx.net/endpoints/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://model.inferx.net/catalog/endpoints |
| 128 | `infomaniak` | Infomaniak | API key | Chat Completions | 可，使用者填入代換後的完整網址 | 型錄、網址變數 | 未逐一查 | 已涵蓋 | https://www.infomaniak.com/en/hosting/ai-services/open-source-models |
| 129 | `io-net` | IO.NET | API key | Chat Completions | 可，`https://api.intelligence.io.solutions/api/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://io.net/docs/guides/intelligence/io-intelligence |
| 130 | `isoquant` | Isoquant | API key | Chat Completions | 可，`https://api.isoquant.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://isoquant.ai/docs |
| 131 | `iteracompute` | IteraCompute | API key | Chat Completions | 可，`https://api.iteracompute.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://iteracompute.com/docs.html |
| 132 | `jalapeno` | Jalapeno Cloud | API key | Chat Completions | 可，`https://api.jalapeno-cloud.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://www.jalapeno-cloud.ai/docs/ |
| 133 | `jiekou` | Jiekou.AI | API key | Chat Completions | 可，`https://api.jiekou.ai/openai` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.jiekou.ai/docs/support/quickstart?utm_source=github_models.dev |
| 134 | `joingonka` | JoinGonka | API key | Chat Completions | 可，`https://gate.joingonka.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://gate.joingonka.ai/docs/models |
| 135 | `jzstoken` | JZSTOKEN | API key | Chat Completions | 可，`https://jzstoken.com/api/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://jzstoken.com |
| 136 | `keln` | Keln | API key | Chat Completions | 可，`https://api.keln.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.keln.ai/models-pricing/ |
| 137 | `kenari` | Kenari | API key | Chat Completions | 可，`https://kenari.id/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://kenari.id/docs |
| 138 | `kilo` | Kilo Gateway | API key | Chat Completions | 可，`https://api.kilo.ai/api/gateway` | 型錄 | 未逐一查 | 已涵蓋 | https://kilo.ai |
| 139 | `kimchi` | Kimchi Inference | API key | Chat Completions | 可，`https://llm.kimchi.dev/openai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.kimchi.dev/docs/model-apis-pricing |
| 140 | `kimi-code-plan-cn` | Kimi For Coding (kimi.com) | API key | Chat Completions | 可，`https://api.kimi.com/coding/v1` | 型錄。ommd 須送出自己的 User-Agent | 允許第三方工具；不得竄改 User-Agent https://www.kimi.com/code/docs/en/benefits.html | 已涵蓋 | https://www.kimi.com/code/docs/en/kimi-code/models.html |
| 141 | `kimi-code-plan-global` | Kimi For Coding (kimi.ai) | API key | Chat Completions | 可，`https://api.kimi.ai/coding/v1` | 型錄。ommd 須送出自己的 User-Agent | 允許第三方工具；不得竄改 User-Agent https://www.kimi.com/code/docs/en/benefits.html | 已涵蓋 | https://www.kimi.com/code/docs/en/kimi-code/models.html |
| 142 | `kitani` | Kitani | API key | Chat Completions | 可，`https://api.kitani.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://kitani.ai/docs |
| 143 | `klavo` | Klavo AI | API key | Chat Completions | 可，`https://api.klavo.ru/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://ai.klavo.ru/docs |
| 144 | `klokintegration` | klokintegration.se | API key | Chat Completions | 可，`https://api-gw.klok.ipaas.se/proxy/kloker-key/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://klokintegration.se/docs/ai-api |
| 145 | `korouter` | KoRouter | API key | Chat Completions | 可，`https://korouter.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://korouter.ai/docs |
| 146 | `kosmik` | Kosmik Compute | API key | Chat Completions | 可，`https://api.koscompute.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://api.koscompute.com/docs/ |
| 147 | `kuae-cloud-coding-plan` | KUAE Cloud Coding Plan | API key | Chat Completions | 可，`https://coding-plan-endpoint.kuaecloud.net/v1` | — | 協議頁沒有讀到條款內容，未查到 https://docs.mthreads.com/kuaecloud/kuaecloud-doc-online/coding_plan/agreement/ | 不做：方案類，條款不明確，待供應商確認 | https://docs.mthreads.com/kuaecloud/kuaecloud-doc-online/coding_plan/ |
| 148 | `kunavo` | Kunavo | API key | Chat Completions | 可，`https://api.kunavo.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://kunavo.com/docs/quickstart?utm_source=models.dev&utm_medium=directory |
| 149 | `liquid` | Architect Inference | API key | Chat Completions | 可，`https://router.inference.ai.exchange/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://liquidinference.ai/docs |
| 150 | `lithosai` | LithosAI | API key | Chat Completions | 可，`https://api.lithosai.cloud/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.lithosai.com |
| 151 | `llmgateway` | DevPass (LLM Gateway) | API key | Chat Completions | 可，`https://api.llmgateway.io/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://llmgateway.io/docs |
| 152 | `llmgateway-providers` | LLM Gateway | API key | Chat Completions | 可，`https://api.llmgateway.io/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://llmgateway.io/docs |
| 153 | `llmtr` | LLMTR | API key | Chat Completions | 可，`https://llmtr.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://llmtr.com/docs |
| 154 | `lmstudio` | LMStudio | API key | Chat Completions | 可（本機），`http://127.0.0.1:1234/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://lmstudio.ai/models |
| 155 | `logits` | Logits | API key | Chat Completions | 可，`https://api.logits.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://logits.com/docs |
| 156 | `longcat` | LongCat | API key | Chat Completions | 可，`https://api.longcat.chat/openai` | 型錄 | 未逐一查 | 已涵蓋 | https://longcat.chat/platform/docs/ |
| 157 | `lowrouter` | LowRouter | API key | Chat Completions | 可，`https://api.lowrouter.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://lowrouter.ai/docs/models/available |
| 158 | `lucidquery` | LucidQuery | API key | Chat Completions | 可，`https://api.lucidquery.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://lucidquery.com/docs |
| 159 | `lyceum` | Lyceum | API key | Chat Completions | 可，`https://api.lyceum.technology/openai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.lyceum.technology/docs/inference/serverless |
| 160 | `lynkr` | Lynkr | API key | Chat Completions | 可（本機），`http://127.0.0.1:8081/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://github.com/Fast-Editor/Lynkr |
| 161 | `mallard` | Mallard AI | API key | Chat Completions | 可，`https://api.mallardai.co.uk/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://mallardai.co.uk/docs/ |
| 162 | `meganova` | Meganova | API key | Chat Completions | 可，`https://api.meganova.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.meganova.ai |
| 163 | `melious` | Melious | API key | Chat Completions | 可，`https://api.melious.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://melious.ai/docs/reference/models |
| 164 | `meragpt` | meraGPT | API key | Chat Completions | 可，`https://meragpt.com/v1` | — | 未逐一查 | 不做：型錄中沒有支援工具的模型，ommd 無法運作 | https://meragpt.com/docs/models |
| 165 | `merge-gateway` | Merge Gateway | API key | 專屬 SDK | 未查到相容端點 | — | 未逐一查 | 不做：協定未確認，等有使用者需求 | https://docs.merge.dev/merge-gateway |
| 166 | `meta` | Meta | API key | Responses（型錄標示） | 可，第 2 批，`https://api.meta.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://dev.meta.ai/docs |
| 167 | `minimax` | MiniMax (minimax.io) | API key | Anthropic Messages | 依型錄的端點不可；相容端點未查 | 自訂供應商的 Anthropic 協定 | 未逐一查 | 新增需求 | https://platform.minimax.io/docs/guides/quickstart |
| 168 | `minimax-cn` | MiniMax (minimax.cn) | API key | Anthropic Messages | 依型錄的端點不可；相容端點未查 | 自訂供應商的 Anthropic 協定 | 未逐一查 | 新增需求 | https://platform.minimax.cn/docs/guides/quickstart-preparation |
| 169 | `minimax-cn-coding-plan` | MiniMax Token Plan (minimax.cn) | API key | Anthropic Messages | 依型錄的端點不可 | 自訂供應商的 Anthropic 協定 | 國際站允許；中國站未另查 | 新增需求 | https://platform.minimax.cn/docs/m-plan/intro |
| 170 | `minimax-coding-plan` | MiniMax Token Plan (minimax.io) | API key | Anthropic Messages | 依型錄的端點不可 | 自訂供應商的 Anthropic 協定 | 允許：支援任何相容協定的 AI 工具 https://platform.minimax.io/docs/m-plan/faq.md | 新增需求 | https://platform.minimax.io/docs/m-plan/intro |
| 171 | `mistral` | Mistral | API key | Chat Completions | 可，`https://api.mistral.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.mistral.ai/getting-started/models/ |
| 172 | `mixlayer` | Mixlayer | API key | Chat Completions | 可，`https://models.mixlayer.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.mixlayer.com |
| 173 | `moark` | Moark | API key | Chat Completions | 可，`https://moark.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://moark.com/docs/openapi/v1#tag/%E6%96%87%E6%9C%AC%E7%94%9F%E6%88%90 |
| 174 | `modal` | Modal | Proxy token；OpenCode 另有探索功能 | Chat Completions | 可，`https://inference.us-west.modal.direct/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://modal.com/docs/guide/endpoints |
| 175 | `model-oracle-ai` | Model Oracle AI | API key | Chat Completions | 可，`https://api.modeloracle.com/api/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://modeloracle.com/setup/ |
| 176 | `modelis` | Modelis | API key | Chat Completions | 可，`https://modelishub.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://modelishub.com/pricing |
| 177 | `modelscope` | ModelScope | API key | Chat Completions | 可，`https://api-inference.modelscope.cn/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://modelscope.cn/docs/model-service/API-Inference/intro |
| 178 | `modular` | Modular | API key | Chat Completions | 可，`https://api.modular.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.modular.com/models |
| 179 | `moneo` | Moneo | API key | Chat Completions | 可，`https://api.moneo.one/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://moneo.one/api.html |
| 180 | `moonshotai` | Moonshot AI | API key | Chat Completions | 可，`https://api.moonshot.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://platform.kimi.ai/docs/api/chat |
| 181 | `moonshotai-cn` | Moonshot AI (China) | API key | Chat Completions | 可，`https://api.moonshot.cn/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://platform.kimi.com/docs/api/chat |
| 182 | `morph` | Morph | API key | Chat Completions | 可，`https://api.morphllm.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.morphllm.com/introduction |
| 183 | `munito` | Munito AI | API key | Chat Completions | 可，`https://api.munito.ai/inference/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.munito.ai/models |
| 184 | `munito-eu` | Munito AI (EU) | API key | Chat Completions | 可，`https://api.eu.munito.ai/inference/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.munito.ai/regions |
| 185 | `nan` | NaN | API key | Chat Completions | 可，`https://api.nan.builders/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://nan.builders/docs/models |
| 186 | `nano-gpt` | NanoGPT | API key | Chat Completions | 可，`https://nano-gpt.com/api/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.nano-gpt.com |
| 187 | `nearai` | NEAR AI Cloud | API key | Chat Completions | 可，`https://cloud-api.near.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.near.ai/ |
| 188 | `nebius` | Nebius Token Factory | API key | Chat Completions | 可，`https://api.tokenfactory.nebius.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.tokenfactory.nebius.com/ |
| 189 | `neon` | Neon | API key | Chat Completions | 可，使用者填入代換後的完整網址 | 型錄、網址變數 | 未逐一查 | 已涵蓋 | https://neon.com/docs |
| 190 | `neosmith` | NeoSmith | API key | Responses（型錄標示） | 可，第 2 批，`https://router.neosmith.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://neosmith.ai/docs |
| 191 | `neuralwatt` | Neuralwatt | API key | Chat Completions | 可，`https://api.neuralwatt.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://portal.neuralwatt.com/docs |
| 192 | `nodecode` | Nodecode | API key | Chat Completions | 可，`https://api.nodecode.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://nodecode.ai/docs/cyber |
| 193 | `nokeep` | nokeep | API key | Chat Completions | 可，`https://nokeep.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://nokeep.ai/docs |
| 194 | `nova` | Nova | API key | Chat Completions | 可，`https://api.nova.amazon.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://nova.amazon.com/dev/documentation |
| 195 | `novita-ai` | Novita AI | API key | Chat Completions | 可，`https://api.novita.ai/openai` | 型錄 | 未逐一查 | 已涵蓋 | https://novita.ai/docs/guides/introduction |
| 196 | `nvidia` | Nvidia | API key | Chat Completions | 可，`https://integrate.api.nvidia.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.api.nvidia.com/nim/ |
| 197 | `oathbreaker` | Oathbreaker AI | API key | Chat Completions | 可，`https://oathbreaker.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://oathbreaker.ai/docs |
| 198 | `obscurify` | Obscurify.ai | API key | Chat Completions | 可，`https://obscurify.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://obscurify.ai/api-docs |
| 199 | `oci` | OCI Generative AI | API key | Chat Completions | 可，`https://inference.generativeai.us-chicago-1.oci.oraclecloud.com/openai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.oracle.com/en-us/iaas/Content/generative-ai/pretrained-models.htm |
| 200 | `ofox` | Ofox | API key | Chat Completions | 可，`https://api.ofox.ai/v1` | 型錄；19 個模型需其他協定 | 未逐一查 | 已涵蓋 | https://ofox.ai/docs |
| 201 | `ollama-cloud` | Ollama Cloud | API key | Chat Completions | 可，`https://ollama.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.ollama.com/cloud |
| 202 | `openai` | OpenAI | API key | Responses | 可，第 2 批，`https://api.openai.com/v1` | 型錄 | 允許（SA-365 [O3]） | 已涵蓋 | https://platform.openai.com/docs/models |
| 203 | `opencode` | OpenCode | API key | Chat Completions | 可，`https://opencode.ai/inference/openai/v1` | 型錄；42 個模型需其他協定 | 未逐一查 | 已涵蓋 | https://opencode.ai/v2/docs/console/models/ |
| 204 | `opencode-go` | OpenCode Go | API key | Chat Completions | 部分：文件要求每個對話送固定的 `x-opencode-session`，靜態 `headers` 做不到 | 會話識別標頭 | 允許其他寫程式代理；須以自己的 User-Agent 表明身分 https://opencode.ai/docs/console/go.md | 新增需求 | https://opencode.ai/v2/docs/console/go/ |
| 205 | `openreason` | OpenReason | API key | Chat Completions | 可，`https://api.openreason.app/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://openreason.app/docs |
| 206 | `openrouter` | OpenRouter | API key | Chat Completions | 可 | 型錄；閘道清單（上下文、價格） | 未逐一查 | 已涵蓋 | https://openrouter.ai/models |
| 207 | `opper` | Opper | API key | Chat Completions | 可，`https://api.opper.ai/v3/compat` | 型錄 | 未逐一查 | 已涵蓋 | https://opper.ai/models |
| 208 | `orcarouter` | OrcaRouter | API key | Chat Completions | 可，`https://api.orcarouter.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.orcarouter.ai |
| 209 | `outerlabs` | Outer Labs | API key | Chat Completions | 可，`https://api.outerlabs.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://outerlabs.ai/docs |
| 210 | `ovhcloud` | OVHcloud AI Endpoints | API key | Chat Completions | 可，`https://oai.endpoints.kepler.ai.cloud.ovh.net/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://www.ovhcloud.com/en/public-cloud/ai-endpoints/catalog// |
| 211 | `paraloncloud` | ParalonCloud | API key | Chat Completions | 可，`https://paraloncloud.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://paraloncloud.com/docs/inference-api |
| 212 | `pareto` | Pareto Inference | API key | Chat Completions | 可，`https://api.paretoinference.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.paretoinference.com/ |
| 213 | `pendra` | Pendra | API key | Chat Completions | 可，`https://api.pendra.ai/api/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://pendra.ai/docs/integrations/opencode |
| 214 | `perplexity` | Perplexity | API key | 專屬 SDK，未查相容端點 | 未查 | — | 未逐一查 | 不做：型錄中沒有支援工具的模型，ommd 無法運作 | https://docs.perplexity.ai |
| 215 | `perplexity-agent` | Perplexity Agent | API key | Responses（型錄標示） | 可，第 2 批，`https://api.perplexity.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.perplexity.ai/docs/agent-api/models |
| 216 | `phala` | Phala | API key | Chat Completions | 可，`https://inference.phala.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.phala.com/phala-cloud/confidential-ai/confidential-model/confidential-ai-api |
| 217 | `phase` | Phase Router | API key | Chat Completions | 可，`https://router.phase.xyz/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://router.phase.xyz/models |
| 218 | `pioneer` | Pioneer | API key | Chat Completions | 可，`https://api.fastino.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://agent.fastino.ai/llms.txt |
| 219 | `poe` | Poe | API key；OpenCode 另有瀏覽器登入（不採用其 client ID） | Chat Completions | 可，`https://api.poe.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://creator.poe.com/docs/external-applications/openai-compatible-api |
| 220 | `poolside` | Poolside | API key | Chat Completions | 可，`https://inference.poolside.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://platform.poolside.ai |
| 221 | `powerspring` | Powerspring | API key | Chat Completions | 可，`https://api.powerspring.eu/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://powerspring.eu/models |
| 222 | `primalabs` | PrimaLabs | API key | Chat Completions | 可，`https://api.primalabs.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.primalabs.ai/inference/models |
| 223 | `prime` | Prime Inference | API key | Chat Completions | 可，`https://api.pinference.ai/api/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.primeintellect.ai/inference/overview |
| 224 | `privatemode-ai` | Privatemode | API key | Chat Completions | 可（本機），`http://localhost:8080/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.privatemode.ai/models/overview/ |
| 225 | `proxystacks` | ProxyStacks Relay | API key | Chat Completions | 可，`https://proxystacks.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://proxystacks.com/en/docs/opencode |
| 226 | `qihang-ai` | QiHang | API key | Chat Completions | 可，`https://api.qhaigc.net/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://www.qhaigc.net/docs |
| 227 | `qiniu-ai` | Qiniu | API key | Chat Completions | 可，`https://api.qnaigc.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://developer.qiniu.com/aitokenapi |
| 228 | `qvac` | QVAC | API key | 專屬 SDK（本機） | 文件有本機 HTTP 伺服器，相容性未查 | — | 未逐一查 | 不做：協定未確認，等有使用者需求 | https://docs.qvac.tether.io/cli/http-server/connection |
| 229 | `rayline` | Rayline | API key | Anthropic Messages | 不可 | 自訂供應商的 Anthropic 協定 | 未逐一查 | 新增需求 | https://docs.rayline.ai/tools/opencode |
| 230 | `reflection` | Reflection | API key | Chat Completions | 可，`https://api.reflection.ai/openai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://developers.reflection.ai/models |
| 231 | `refuseless` | Refuseless | API key | Chat Completions | 可，`https://api.refuseless.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.refuseless.com/models |
| 232 | `regolo-ai` | Regolo AI | API key | Chat Completions | 可，`https://api.regolo.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.regolo.ai/ |
| 233 | `requesty` | Requesty | API key | Chat Completions | 可，`https://router.requesty.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://requesty.ai/solution/llm-routing/models |
| 234 | `respan` | Respan | API key | Chat Completions | 可，`https://gateway.respan.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://respan.ai/docs/gateway/overview |
| 235 | `routing-run` | routing.run | API key | Chat Completions | 可，`https://api.routing.run/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://app.routing.run/docs |
| 236 | `ruapi` | RuAPI | API key | Chat Completions | 可，`https://www.ruapi.ai/v1` | 型錄；3 個模型需其他協定 | 未逐一查 | 已涵蓋 | https://www.ruapi.ai/pricing?lng=en |
| 237 | `runcrate` | Runcrate | API key | Chat Completions | 可，`https://api.runcrate.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://www.runcrate.ai/docs/models/overview |
| 238 | `runinfra` | RunInfra | API key | Chat Completions | 可，`https://api.runinfra.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://www.rightnowai.co/docs/open-models |
| 239 | `sagg` | SAGG | API key | Chat Completions | 可，`https://api.privatedeskai.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://api.privatedeskai.com/docs |
| 240 | `sakana` | Sakana AI | API key | Chat Completions | 可，`https://api.sakana.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://console.sakana.ai/models |
| 241 | `salad-cloud` | SaladCloud AI Gateway | API key | Chat Completions | 可，`https://ai.salad.cloud/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.salad.com/ai-gateway/explanation/overview |
| 242 | `sambanova` | SambaNova | API key | Chat Completions | 可，`https://api.sambanova.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.sambanova.ai/cloud/docs/get-started/supported-models |
| 243 | `sandbase` | SandBase | API key | Chat Completions | 可，`https://api.sandbase.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://www.sandbase.ai/docs/model-api-reference/llm-models |
| 244 | `sap-ai-core` | SAP AI Core | 服務金鑰換 OAuth 權杖 | 專屬 SDK | 不可 | — | 未逐一查 | 不做：需要專屬權杖流程，等有使用者需求 | https://help.sap.com/docs/sap-ai-core |
| 245 | `sarvam` | Sarvam AI | API key | Chat Completions | 可，`https://api.sarvam.ai/v2` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.sarvam.ai/api/token-factory/models |
| 246 | `saygm` | SayGM | API key | Chat Completions | 可，`https://api.saygm.com/v1` | 型錄；27 個模型需其他協定 | 未逐一查 | 已涵蓋 | https://saygm.com |
| 247 | `scaleway` | Scaleway | API key | Chat Completions | 可，`https://api.scaleway.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://www.scaleway.com/en/docs/generative-apis/ |
| 248 | `scnet-token-plan` | SCNet Token Plan | API key | Chat Completions | 可，`https://api.scnet.cn/api/llm/v1` | — | **有限制**：只限 AI 工具互動使用，禁止自動化 https://www.scnet.cn/ac/openapi/doc/2.0/moduleapi/plans/token-plan.html | 不做：`-p` 與排程會違規 | https://www.scnet.cn/ac/openapi/doc/2.0/moduleapi/plans/token-plan.html |
| 249 | `scx-ai` | SCX.ai | API key | Chat Completions | 可，`https://api.scx.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://platform.scx.ai/docs |
| 250 | `sensenova` | SenseNova (China) | API key | Chat Completions | 可，`https://token.sensenova.cn/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://platform.sensenova.cn/docs |
| 251 | `siliconflow` | SiliconFlow | API key | Chat Completions | 可，`https://api.siliconflow.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://cloud.siliconflow.com/models |
| 252 | `siliconflow-cn` | SiliconFlow (China) | API key | Chat Completions | 可，`https://api.siliconflow.cn/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://cloud.siliconflow.com/models |
| 253 | `snowflake-cortex` | Snowflake Cortex | PAT；OpenCode 另有瀏覽器登入 | Chat Completions | 可，使用者填入代換後的完整網址 | 型錄、網址變數 | 未逐一查 | 已涵蓋 | https://docs.snowflake.com/en/user-guide/snowflake-cortex/cortex-rest-api |
| 254 | `sokkan` | SOKKAN Router | API key | Chat Completions | 可，`https://router.sokkan.ch/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://router.sokkan.ch/docs |
| 255 | `sparrowcodes` | SparrowCodes | API key | Chat Completions | 可，`https://api.sparrowcodes.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://sparrowcodes.com/models |
| 256 | `stackit` | STACKIT | API key | Chat Completions | 可，`https://api.openai-compat.model-serving.eu01.onstackit.cloud/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.stackit.cloud/products/data-and-ai/ai-model-serving/basics/available-shared-models |
| 257 | `standardcompute` | Standard Compute | API key | Chat Completions | 可，`https://api.stdcmpt.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.standardcompute.com/models |
| 258 | `steadyrouter` | SteadyRouter | API key | Chat Completions | 可，`https://api.steadyrouter.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://www.steadyrouter.com/site/docs.html?utm_source=models.dev |
| 259 | `stepfun` | StepFun (China) | API key | Chat Completions | 可，`https://api.stepfun.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://platform.stepfun.com/docs/zh/overview/concept |
| 260 | `stepfun-ai` | StepFun (Global) | API key | Chat Completions | 可，`https://api.stepfun.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://platform.stepfun.ai/docs/en/overview/concept |
| 261 | `stepfun-ai-step-plan` | StepFun Step Plan (Global) | API key | Chat Completions | 可，`https://api.stepfun.ai/step_plan/v1` | 型錄 | 允許：文件寫明不限平台 https://platform.stepfun.ai/docs/en/step-plan/overview （中國站未另查） | 已涵蓋 | https://platform.stepfun.ai/docs/en/step-plan/integrations/reasoning-api |
| 262 | `stepfun-step-plan` | StepFun Step Plan (China) | API key | Chat Completions | 可，`https://api.stepfun.com/step_plan/v1` | 型錄 | 允許：文件寫明不限平台 https://platform.stepfun.ai/docs/en/step-plan/overview （中國站未另查） | 已涵蓋 | https://platform.stepfun.com/docs/zh/step-plan/integrations/reasoning-api |
| 263 | `stepping-stone` | stepping stone AG | API key | Chat Completions | 可，`https://llm.stoney-cloud.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://www.stepping-stone.ch/en/products/artificial-intelligence |
| 264 | `subconscious` | Subconscious | API key | Anthropic Messages | 不可 | 自訂供應商的 Anthropic 協定 | 未逐一查 | 新增需求 | https://docs.subconscious.dev |
| 265 | `submodel` | submodel | API key | Chat Completions | 可，`https://llm.submodel.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://submodel.gitbook.io |
| 266 | `subq` | SubQ | API key | Chat Completions | 可，`https://api.subq.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.subq.ai/ |
| 267 | `superbot-gg` | superbot | API key | Chat Completions | 可，`https://api.superbot.gg/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://superbot.gg/api |
| 268 | `synthetic` | Synthetic | API key | Chat Completions | 可，`https://api.synthetic.new/openai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://synthetic.new/pricing |
| 269 | `synthorai` | Synthorai | API key | Chat Completions | 可，`https://synthorai.io/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://synthorai.io/docs/ |
| 270 | `teamorouter` | TeamoRouter | API key | Chat Completions | 可，`https://api.teamorouter.com/v1` | 型錄；2 個模型需其他協定 | 未逐一查 | 已涵蓋 | https://teamorouter.com/docs/api-integration |
| 271 | `teapot-router` | Teapot Router | API key | Chat Completions | 可，`https://api.teapotrouter.com/v1` | 型錄；5 個模型需其他協定 | 未逐一查 | 已涵蓋 | https://teapotrouter.com/docs |
| 272 | `tencent-coding-plan` | Tencent Coding Plan (China) | API key | Chat Completions | 可，`https://api.lkeap.cloud.tencent.com/coding/v3` | — | 官方頁面須執行腳本才能顯示，原文沒有讀到 https://cloud.tencent.com/document/product/1772/128947 | 不做：方案類，條款不明確，待供應商確認 | https://cloud.tencent.com/document/product/1772/128947 |
| 273 | `tencent-token-plan` | Tencent Token Plan | API key | Chat Completions | 可，`https://tokenhub.tencentmaas.com/plan/v3` | — | 官方頁面須執行腳本才能顯示，原文沒有讀到 https://cloud.tencent.com/document/product/1823/130060 | 不做：方案類，條款不明確，待供應商確認 | https://cloud.tencent.com/document/product/1823/130060 |
| 274 | `tencent-token-plan-intl` | Tencent Token Plan (International) | API key | Chat Completions | 可，`https://tokenhub-intl.tencentcloudmaas.com/plan/v3` | — | 官方頁面沒有內容，未查到 | 不做：方案類，條款不明確，待供應商確認 | https://intl.cloud.tencent.com/document/product/1300/81315 |
| 275 | `tencent-tokenhub` | Tencent TokenHub | API key | Chat Completions | 可，`https://tokenhub.tencentmaas.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://cloud.tencent.com/document/product/1823/130050 |
| 276 | `tensorx` | TensorX | API key | Chat Completions | 可，`https://api.tensorx.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.tensorx.ai/ |
| 277 | `tenstorrent` | Tenstorrent | API key | Chat Completions | 可，`https://console.tenstorrent.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://console.tenstorrent.com |
| 278 | `the-grid-ai` | The Grid AI | API key | Chat Completions | 可，`https://api.thegrid.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://thegrid.ai/docs |
| 279 | `therouter` | TheRouter | API key | Chat Completions | 可，`https://api.therouter.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://therouter.ai/docs/quickstart/ |
| 280 | `thinkingmachines` | Thinking Machines | API key | Anthropic Messages | 不可 | 自訂供應商的 Anthropic 協定 | 未逐一查 | 新增需求 | https://tinker-docs.thinkingmachines.ai/tinker/compatible-apis/anthropic/ |
| 281 | `tinfoil` | Tinfoil | API key | Chat Completions | 可，`https://inference.tinfoil.sh/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.tinfoil.sh |
| 282 | `toapis` | ToAPIs | API key | Chat Completions | 可，`https://toapis.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.toapis.com |
| 283 | `togetherai` | Together AI | API key | Chat Completions | 可，`https://api.together.xyz/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.together.ai/docs/serverless-models |
| 284 | `tokengo` | TokenGo | API key | Chat Completions | 可，`https://api.tokengo.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://www.tokengo.com/docs |
| 285 | `tokenharbor` | Token Harbor | API key | Chat Completions | 可，`https://tokenharbor.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://tokenharbor.ai/docs |
| 286 | `tokenify` | Tokenify | API key | Chat Completions | 可，`https://api.tokenify.dev/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://www.tokenify.dev/docs/ |
| 287 | `tokenlab` | TokenLab | API key | Chat Completions | 可，`https://api.tokenlab.sh/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://tokenlab.sh/docs |
| 288 | `tokenrouter` | TokenRouter | API key | Chat Completions | 可，`https://api.tokenrouter.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://www.tokenrouter.com/docs/tokenrouter-feature-guide/ |
| 289 | `tokenwatt` | TokenWatt | API key | Chat Completions | 可，`https://api.tokenwatt.io/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://www.tokenwatt.io/api.html |
| 290 | `trustedrouter` | TrustedRouter | API key | Chat Completions | 可，`https://api.trustedrouter.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://trustedrouter.com/docs |
| 291 | `trustedtokens` | TrustedTokens | API key | Chat Completions | 可，`https://api.trustedtokens.eu/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://trustedtokens.eu/docs |
| 292 | `umans-ai` | Umans AI | API key | Chat Completions | 可，`https://api.code.umans.ai/v1` | 型錄 | 允許：文件列「Any other tool」 https://app.umans.ai/offers/code/docs | 已涵蓋 | https://app.umans.ai/offers/code/docs/orgs |
| 293 | `umans-ai-coding-plan` | Umans AI Coding Plan | API key | Chat Completions | 可，`https://api.code.umans.ai/v1` | 型錄 | 允許：文件列「Any other tool」 https://app.umans.ai/offers/code/docs | 已涵蓋 | https://app.umans.ai/offers/code/docs |
| 294 | `unbiased` | Pareto by Unbiased | API key | Chat Completions | 可，`https://api.unbiased.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://unbiased.ai/developers/ |
| 295 | `uncensuredai` | UncensuredAI | API key | Chat Completions | 可，`https://uncensuredai.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://uncensuredai.com/en/api/reference |
| 296 | `unorouter` | UnoRouter | API key | Chat Completions | 可，`https://api.unorouter.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://unorouter.com/models |
| 297 | `unrestricted` | Unrestricted | API key | Chat Completions | 可，`https://api.unrestricted.sh/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://unrestricted.sh/reference |
| 298 | `uplinkswitch` | UplinkSwitch | API key | Chat Completions | 可，`https://api.uplinkswitch.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://uplinkswitch.ai/models |
| 299 | `upstage` | Upstage | API key | Chat Completions | 可，`https://api.upstage.ai/v1/solar` | 型錄 | 未逐一查 | 已涵蓋 | https://developers.upstage.ai/docs/apis/chat |
| 300 | `vancine` | Vancine | API key | Chat Completions | 可，`https://vancine.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://vancine.com/docs |
| 301 | `venice` | Venice AI | API key | Chat Completions | 可，`https://api.venice.ai/api/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.venice.ai |
| 302 | `vercel` | Vercel AI Gateway | API key | Chat Completions | 可，`https://ai-gateway.vercel.sh/v1` | 型錄；9 個模型需其他協定 | 未逐一查 | 已涵蓋 | https://github.com/vercel/ai/tree/5eb85cc45a259553501f535b8ac79a77d0e79223/packages/gateway |
| 303 | `verda` | Verda | API key | Chat Completions | 可，`https://inference.verda.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.verda.com/inference/quickstart/ |
| 304 | `vispark` | Vispark | API key | Chat Completions | 可，`https://api.lab.vispark.in/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://lab.vispark.in/#vision |
| 305 | `vivgrid` | Vivgrid | API key | Responses（型錄標示） | 可，第 2 批，`https://api.vivgrid.com/v1` | 型錄；8 個模型需其他協定 | 未逐一查 | 已涵蓋 | https://docs.vivgrid.com/models |
| 306 | `volcengine` | Volcengine Ark | API key | Chat Completions | 可，`https://ark.cn-beijing.volces.com/api/v3` | 型錄 | 未逐一查 | 已涵蓋 | https://www.volcengine.com/docs/82379/1330310 |
| 307 | `volcengine-coding-plan` | Volcengine Ark Coding Plan | API key | Chat Completions | 可，`https://ark.cn-beijing.volces.com/api/coding/v3` | — | 火山站未查到明文；同產品的 BytePlus 站寫明只限支援的編程工具 https://docs.byteplus.com/docs/en/modelark/coding-plan-personal-plan-overview.md | 不做：待供應商確認。`volcengine` 可用 | https://www.volcengine.com/docs/82379/1928261 |
| 308 | `vultr` | Vultr | API key | Chat Completions | 可，`https://api.vultrinference.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://api.vultrinference.com/ |
| 309 | `wafer.ai` | Wafer | API key | Chat Completions | 可，`https://pass.wafer.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.wafer.ai/serverless/models |
| 310 | `wallaby` | Wallaby | API key | Chat Completions | 可，`https://api.wallabytoken.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://wallabytoken.com/docs |
| 311 | `wally` | Wally | API key | Chat Completions | 可，`https://inference.runanywhere.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.runanywhere.ai/wally-cloud/api |
| 312 | `wandb` | CoreWeave | API key | Chat Completions | 可，`https://api.inference.wandb.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.coreweave.com/products/inference/serverless |
| 313 | `watsonx` | watsonx.ai | IAM 金鑰與專案 id | 專屬 SDK | 未查到固定 key 的相容端點 | — | 未逐一查 | 不做：需要專屬認證，等有使用者需求 | https://www.ibm.com/docs/en/watsonx/saas?topic=solutions-supported-foundation-models |
| 314 | `watt` | Watt Cloud | API key | Chat Completions | 可，`https://api.watt-cloud.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://www.watt-cloud.com/docs/ |
| 315 | `xai` | SpaceXSI | API key | Responses（Chat 已標為 deprecated） | 可，第 2 批，`https://api.x.ai/v1` | 型錄 | API key 允許；訂閱不採用（SA-365 [X1][X2]） | 已涵蓋 | https://docs.x.ai/docs/models |
| 316 | `xiaomi` | Xiaomi | API key | Chat Completions | 可，`https://api.xiaomimimo.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://platform.xiaomimimo.com/#/docs |
| 317 | `xiaomi-token-plan-ams` | Xiaomi Token Plan (Europe) | API key | Chat Completions | 可，`https://token-plan-ams.xiaomimimo.com/v1` | — | **有限制**：額度只限編程工具，禁止自動化腳本（搜尋摘要，原頁沒有讀到）https://platform.xiaomimimo.com/docs/en-US/tokenplan/subscription | 不做：`-p` 與排程可能違規，待確認。`xiaomi` 可用 | https://platform.xiaomimimo.com/#/docs |
| 318 | `xiaomi-token-plan-cn` | Xiaomi Token Plan (China) | API key | Chat Completions | 可，`https://token-plan-cn.xiaomimimo.com/v1` | — | **有限制**：額度只限編程工具，禁止自動化腳本（搜尋摘要，原頁沒有讀到）https://platform.xiaomimimo.com/docs/en-US/tokenplan/subscription | 不做：`-p` 與排程可能違規，待確認。`xiaomi` 可用 | https://platform.xiaomimimo.com/#/docs |
| 319 | `xiaomi-token-plan-sgp` | Xiaomi Token Plan (Singapore) | API key | Chat Completions | 可，`https://token-plan-sgp.xiaomimimo.com/v1` | — | **有限制**：額度只限編程工具，禁止自動化腳本（搜尋摘要，原頁沒有讀到）https://platform.xiaomimimo.com/docs/en-US/tokenplan/subscription | 不做：`-p` 與排程可能違規，待確認。`xiaomi` 可用 | https://platform.xiaomimimo.com/#/docs |
| 320 | `xpersona` | Xpersona | API key | Chat Completions | 可，`https://www.xpersona.co/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://www.xpersona.co/docs |
| 321 | `xxapi` | xxapi | API key | Chat Completions | 可，`https://xxapi.ai/v1` | 型錄；10 個模型需其他協定 | 未逐一查 | 已涵蓋 | https://docs.xxapi.ai/opencode |
| 322 | `zai` | Z.AI | API key | Chat Completions | 可，`https://api.z.ai/api/paas/v4` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.z.ai/guides/overview/pricing |
| 323 | `zai-coding-plan` | Z.AI Coding Plan | API key | Chat Completions | 可，`https://api.z.ai/api/coding/paas/v4` | — | **不允許**：只限官方列出的工具，ommd 不在清單 https://docs.z.ai/devpack/tool/others.md | 不做：須先由 Z.AI 列入支援清單。`zai`（按量計費）可用 | https://docs.z.ai/devpack/overview |
| 324 | `zeldoc` | Zeldoc | API key | Chat Completions | 可，`https://api.zeldoc.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.zeldoc.ai |
| 325 | `zenifra` | Zenifra | API key | Chat Completions | 可，`https://ai.zenifra.com/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.zenifra.com |
| 326 | `zenmux` | ZenMux | API key | Chat Completions | 可，`https://zenmux.ai/api/v1` | 型錄；19 個模型需其他協定 | 未逐一查 | 已涵蓋 | https://docs.zenmux.ai |
| 327 | `zerogpu` | ZeroGPU | API key | Chat Completions | 可，`https://api.zerogpu.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.zerogpu.ai/docs/model-catalog |
| 328 | `zhipuai` | Zhipu AI | API key | Chat Completions | 可，`https://open.bigmodel.cn/api/paas/v4` | 型錄 | 未逐一查 | 已涵蓋 | https://docs.bigmodel.cn/cn/guide/start/pricing |
| 329 | `zhipuai-coding-plan` | Zhipu AI Coding Plan | API key | Chat Completions | 可，`https://open.bigmodel.cn/api/coding/paas/v4` | — | **不允許**：只限官方指定的工具 https://docs.bigmodel.cn/cn/coding-plan/overview.md | 不做：須先由智譜列入支援清單。`zhipuai`（按量計費）可用 | https://docs.bigmodel.cn/cn/coding-plan/overview |
| 330 | `zro` | Zro | API key | Chat Completions | 可，`https://zro.moonmath.ai/v1` | 型錄 | 未逐一查 | 已涵蓋 | https://zro.moonmath.ai/ |
| 331 | `openai（ChatGPT 訂閱）` | ChatGPT | OAuth，動態註冊 | Responses | 不可 | REQ-324 | 允許（SA-365 [O1]） | 另案：SA-366 | https://opencode.ai/docs/providers#chatgpt |
| 332 | `google（AI Ultra 訂閱）` | Google AI Ultra | OAuth | 專屬 | 不可 | — | **不允許**：只限官方列出的應用程式（SA-365 [E1][E2]） | 不做：條款不允許 | https://opencode.ai/docs/providers#google |
| 333 | `claude-agent` | Claude Agent | 使用者已登入的 Claude Code | 執行 `claude` | 不可 | — | 不明確（SA-365 [C1][C2]） | 不做：待供應商確認 | https://opencode.ai/docs/providers#claude-agent |
| 334 | `ollama` | Ollama | 無；可選 API key | Chat Completions、Responses | 可 | 登入範本 | 本機軟體 | 已涵蓋 | https://opencode.ai/docs/providers#ollama |
| 335 | `vllm` | vLLM | 無；可選 API key | Chat Completions | 可 | 登入範本 | 本機軟體 | 已涵蓋 | https://opencode.ai/docs/providers#runtimes |
| 336 | `litellm` | LiteLLM | API key；OpenCode 另有公司登入 | Chat Completions | 可 | 閘道清單、快取標記 | 自行架設 | 已涵蓋 | https://opencode.ai/docs/providers#litellm |
| 337 | `kong` | Kong AI Gateway | `apikey` 標頭 | Chat Completions | 可，金鑰寫在 `headers`（1b） | 金鑰標頭名稱 | 自行架設 | 已涵蓋 | https://opencode.ai/docs/providers#kong-ai-gateway |
| 338 | `bifrost` | Bifrost | `x-bf-vk` 標頭 | Chat Completions | 可，金鑰寫在 `headers`（1b） | 金鑰標頭名稱、閘道清單 | 自行架設 | 已涵蓋 | https://opencode.ai/docs/providers#bifrost |
| 339 | `portkey` | Portkey | API key，可用 bearer | Chat Completions | 可，附加標頭寫在 `headers`（1b） | 型錄 | 未逐一查 | 已涵蓋 | https://opencode.ai/docs/providers#portkey |

**Done：** 2026-12-24 sa。機制對照、供應商對照（339 列）、缺口 6 批與 README 建議文字都已完成。REQ-323 已依第一段裁決修改（589fd5943）。待 PM 裁決 2 項。
