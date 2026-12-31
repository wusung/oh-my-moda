# REQ-325：內建供應商型錄

**狀態：** PM 已採用（2026-12-24），OQ-1～OQ-5 全部裁決。**任務：** SA-369。**前置：** REQ-323 1b 合入。
**來源：** 使用者 2026-12-24 指示完整參考 OpenCode；SA-368 對照與 PM 裁決；型錄資料 https://models.dev （MIT，https://github.com/anomalyco/models.dev ）；OpenCode 文件 https://opencode.ai/docs/providers/ 。
**相關：** REQ-323（自訂供應商）、REQ-221（登入與憑證）、REQ-324（ChatGPT 訂閱）、REQ-326（Anthropic 協定）、REQ-034／081（計價）。

# 功能描述
使用者選擇供應商並輸入 API key 就能使用，不必手寫端點、上下文與價格。型錄隨執行檔附帶，不連外更新。

CC 沒有對應功能，本 REQ 全部屬 ommd 自訂，理由同 REQ-323。

# 使用者故事
- 我有 Groq 的 API key，執行 `ommd auth login` 選 Groq、貼上金鑰，就能使用 `groq/<模型>`。
- 我在輸入金鑰前，想知道金鑰會送到哪個主機，以及 ommd 是否查證過這家供應商。
- 我已在環境設定 `OPENAI_API_KEY`，想直接沿用，不另存一份。
- 我在本機執行 Ollama，想用選單設定，不查連接埠。

# 資料盤點（models.dev，2026-12-24 下載）
型錄共 330 個供應商、10,773 個模型。扣除下列項目後，294 個供應商可以列入：

| 扣除 | 數量 | 理由 |
|---|---|---|
| SA-368 列為「不做」且在型錄中 | 25 | 條款不允許或不明確、舊別名、沒有支援工具的模型、需要專屬認證 |
| `github-copilot` | 1 | 另案 SA-367 |
| `azure`、`amazon-bedrock`、`google-vertex` | 3 | 型錄沒有固定網址。前兩者仍可手寫自訂供應商；雲端認證見 SA-373 |
| `opencode-go` | 1 | 需要會話識別標頭（SA-372） |
| 網址含變數：`snowflake-cortex`、`neon`、`cloudflare-workers-ai`、`infomaniak`、`databricks`、`cloudflare-ai-gateway` | 6 | SA-374。使用者可手寫完整網址 |

這 294 個供應商的模型依 FR-325-03 篩選後：

| ommd 支援的協定 | 供應商 | 模型 | 精簡資料壓縮後 |
|---|---|---|---|
| Chat Completions（1b） | 276 | 7,552 | 187 KB |
| 加上 Responses（REQ-323 第 2 批） | 285 | 7,949 | 198 KB |
| 加上 Anthropic Messages（REQ-326） | 294 | 8,161 | 202 KB |

數字由 `sa-tmp/sa-369/size.py` 計算，實際數量以產生時的快照為準。沒有向任何供應商送出請求。

# 功能需求

## 一、型錄資料
- **FR-325-01 產生方式：** repo 內存一份精簡後的快照，由腳本從 models.dev 下載檔產生。
  - 只有維護者手動執行腳本時才連網。編譯、測試與執行 ommd 都不為型錄連網。
  - 快照記錄資料日期、來源網址與原始檔的 SHA-256。同一輸入產生的結果逐位元相同。
- **FR-325-02 只列已核准的供應商：** 另有一份人工維護的清單，決定哪些 id 可以列入。
  - 每筆含 id、分組、是否查證，以及查證依據的網址與日期；型錄沒有端點時另含 `baseURL` 與依據。
  - 快照出現清單以外的 id 時不列入，腳本列出它們。models.dev 新增供應商不會自動進入 ommd。
  - SA-368 列為「不做」的項目記在排除清單並附理由。同一 id 同時出現在兩份清單時，腳本失敗。
- **FR-325-03 模型篩選：** 只保留符合全部條件的模型：
  - 支援工具呼叫，輸出含文字，狀態不是 `deprecated`；
  - 協定是 ommd 已支援的。之後新增協定時，重新產生即可列入；
  - 模型層的端點與供應商的 `baseURL` 主機相同。主機不同就不列入，避免金鑰送到登入時沒有顯示的主機。
  - 沒有任何模型符合時，供應商不列入。
- **FR-325-04 端點檢查：** 每個 `baseURL` 都須符合 FR-323-05。不符合時腳本失敗，不得略過。
- **FR-325-05 欄位轉換：**

| 型錄 | REQ-323 的欄位 |
|---|---|
| `limit.context`、`limit.output` | 同名。型錄另有 `limit.input` 時，context 取較小者 |
| `modalities.input` | `capabilities.input`，只取 `text`、`image` |
| `reasoning`、`reasoning_options` 的 `effort` | `capabilities.reasoning.supported`、`effort`。只取 ommd 有的等級 |
| `cost` | FR-325-16 |
| `npm`、`shape` | `api` |
| `env` | 只取金鑰變數（FR-325-06） |

- **FR-325-06 金鑰變數與一般設定分開：** 快照只收金鑰變數。`AWS_REGION`、帳號 id、專案 id、主機名稱等不是金鑰，不得放入 `env`，否則 FR-323-18 會讓它們從 Bash 環境消失。列入的名稱由人工清單確認；快照出現未確認的名稱時，腳本失敗。
- **FR-325-07 授權：** 發行檔須附 models.dev 的 MIT 授權全文與著作權聲明。`ommd doctor` 顯示型錄的資料日期與來源。

## 二、選擇供應商與登入
- **FR-325-08 選單：** `ommd auth login`（TTY、沒給 `--provider`）與 `/login` 使用同一份清單，可輸入文字篩選，順序為：
  1. `moda`（預設），以及 `chatgpt`（REQ-324 合入後）；
  2. **已查證的供應商**，順序由人工清單決定；
  3. **本機軟體**；
  4. 最後一列「其他供應商（未經 ommd 查證）」，**預設收合**，選取後才展開，依名稱排序。
  - 輸入文字篩選時，未展開也能直接找到第 4 組的供應商。第 4 組的每一列都標示「未經 ommd 查證」。
  - 每列顯示名稱、id 與主機。
- **FR-325-09「已查證」的條件：** 讀過官方文件，確認 API 主機與官方記載相同，而且條款沒有禁止使用者以自己的 API key 在第三方工具使用。它不代表 ommd 實際測試過，也不是品質或安全的背書。第一版名單見附錄。
- **FR-325-10 輸入金鑰前的說明：** 提示輸入之前必須顯示：
  - 供應商名稱與 id，以及 `baseURL` 的完整主機名稱；
  - 「金鑰與對話內容會送到這個主機」；
  - 供應商的文件網址；
  - 未查證者另顯示：「未經 ommd 查證。可能是轉售商，請自行確認其條款與可信度。」
  - `--provider <id>` 與非 TTY（從 stdin 讀金鑰）也要顯示，寫到 stderr。非 TTY 不要求確認，避免破壞腳本。
- **FR-325-11 沿用環境變數：** 該供應商的金鑰變數已有值時，TTY 可選「使用環境變數 `<名稱>`」。
  - 只記錄供應商與變數名稱，不複製值。之後變數沒有值時，依 FR-323-13 報錯。
  - 有多個供應商使用同一個變數（例如 `MINIMAX_API_KEY`），所以不得只因變數存在就自動連線。
- **FR-325-12 登入後：**
  - 儲存後本會話立即可用，不自動切換目前的模型；顯示 `/model <id>/<模型>` 的用法。
  - 不送測試請求。金鑰錯誤在第一次使用時依 FR-323-21 說明。
  - 說明之後以 `<id>/` 開頭的模型名稱會送往該供應商，不再送往 moda。
- **FR-325-13 本機軟體的登入範本：** 提供 `ollama`、`vllm`、`lmstudio`：

| id | 預設 `baseURL` |
|---|---|
| `ollama` | `http://127.0.0.1:11434/v1` |
| `vllm` | `http://127.0.0.1:8000/v1` |
| `lmstudio` | `http://127.0.0.1:1234/v1` |

  - 登入時顯示預設網址並可修改，規則同 FR-323-05。金鑰可留空，留空時不送 `Authorization`。
  - 儲存後查詢一次 `{baseURL}/models` 並列出模型。連不上仍然儲存，並說明須先啟動該軟體。
  - 不在使用者選擇之前探測本機連接埠（REQ-323 OQ-4）。
  - 型錄中其他使用本機網址的供應商（`atomic-chat`、`lynkr`、`privatemode-ai`）同樣放在本機軟體組，並標示未查證。

## 三、連線與解析
- **FR-325-14 何時算已定義：** 型錄供應商符合下列任一條件，才視為 FR-323-07 的「已定義」：
  - 以 `auth login` 連線；
  - 可信的設定層有 `providers.<id>`，且沒有寫 `baseURL`，例如 `"openai": {}`。此時由型錄補上 `baseURL`、`api`、`env` 與模型資料，使用者寫的欄位優先。適合 CI 使用。
  - 可信的設定層寫了 `baseURL` 時，視為完全自訂的供應商：型錄只補模型資料，不補 `env`、`api` 與價格，型錄內的模型名稱也不算已驗證，仍依 FR-323-10 查詢。
  - 專案層與 local 層的限制（FR-323-03、09、29、30）全部適用。專案層寫 `"openai": {}` 不會使它成為已定義。
- **FR-325-15 金鑰綁定主機：** 以 `auth login` 儲存憑證時，一併記錄當時端點的協定、主機名稱與連接埠。
  - 之後該 id 的這三項任一項不同（型錄更新，或使用者改寫 `baseURL`）時，不送出這筆憑證，並說明新舊端點、要求重新登入。只改路徑時不必重新登入。
  - 使用環境變數的連線同樣適用。
  - 本功能之前儲存、沒有這項紀錄的憑證，在第一次使用時記錄當時的端點。
  - 理由：型錄由外部維護，更新 ommd 不應讓既有金鑰送往使用者沒看過的主機。
  - **例外（PM 2026-12-31）：** 只以設定檔 `"openai": {}` 啟用、從未 `auth login` 的連線沒有紀錄，不做主機比對。型錄更新 PR 的說明須列出主機差異；`docs/usage.md` 寫明這種連線的金鑰沒有綁定主機，升級前應看更新說明。
- **FR-325-16 價格：** 型錄供應商使用型錄價格，單價順序為 `modelPricing` → 型錄 → 預設價。
  - `costBasis` 為 `list`。`/usage` 標示「型錄價格（<資料日期>），僅供估算」。
  - 型錄有分級價格時，依該次請求的輸入量選用。
  - 沒有價格時依 FR-323-24 處理，不當作免費。型錄明確寫 0 才以 0 計。
  - `modelPricing` 的 `multiplier` 與 `*` 不套用在型錄價格，與自訂供應商相同（PM 2026-12-31）。
- **FR-325-17 模型驗證與列出：**
  - 型錄內的模型直接接受，不發網路請求。不在型錄內的名稱依 FR-323-10 查詢 `{baseURL}/models`。
  - `--list-models` 與 `/model` 只列**已連線**的供應商，內容為型錄與 `models` 的合併結果，不發網路請求。沒有連線的供應商不列出。
  - 本機軟體沒有型錄模型（`lmstudio` 也不使用型錄清單），一律查詢 `{baseURL}/models`。
- **FR-325-18 子程序環境：** FR-323-18 只套用到已連線供應商實際使用的變數。貼上金鑰登入的供應商，以及沒有連線的供應商，不移除任何變數。例如沒有連線 Hugging Face 時，Bash 內的 `HF_TOKEN` 照常存在。
- **FR-325-19 狀態與登出：** `auth status` 列出已連線的供應商、方法、主機與是否查證；使用環境變數者列出變數名稱。`auth logout --provider <id>` 移除連線。設定檔仍有定義時，說明它仍然有效。
- **FR-325-20 `ANTHROPIC_API_KEY`：** `anthropic` 的型錄資料不預設讀取 `ANTHROPIC_API_KEY`，只能貼上金鑰，或由使用者自行寫 `providers.anthropic.env`。
  - 任何已定義供應商的 `env` 列出 `ANTHROPIC_API_KEY` 或 `ANTHROPIC_AUTH_TOKEN` 時，moda 不得再把該變數當作舊名後備。
  - 一般情況的限制見 REQ-184 FR-184-08（D-242）。本條另外涵蓋端點來自 `ANTHROPIC_BASE_URL` 的情況：使用者已把變數指定給某個供應商，就不再作為 moda 的後備。

## 四、說明文件
- **FR-325-21：** `docs/usage.md` 須說明：
  - 登入步驟、`"openai": {}` 的用法與 CI 範例；
  - 「已查證」的意義與限制，型錄的資料日期、來源與授權；
  - 型錄價格只是估算，以供應商帳單為準；
  - 部分供應商的寫程式方案限制可用工具或禁止自動化；未列入的方案由使用者自行判斷；
  - 使用環境變數連線時，Bash 內會收不到該變數。

# 非功能需求
- NFR-325-01：沒有連線任何型錄供應商時，請求與輸出跟本次修改前相同；啟動時不解析型錄。
- NFR-325-02：型錄使執行檔增加的大小不超過 500 KB。
- NFR-325-03：首次載入型錄不超過 100 ms，選單開啟後篩選沒有可感知的延遲。
- NFR-325-04：型錄載入、選單、連線紀錄與價格各自一個檔；型錄資料不寫成 Rust 程式碼。
- NFR-325-05：型錄的名稱、文件網址與模型名稱視為不可信文字，顯示前移除終端控制字元。

# 驗收標準
隔離 HOME、假金鑰、本機 stub。需要指向 stub 時，測試以程式內注入的型錄替換；正式執行檔不提供更換型錄的開關。

| AC | 對應 | 步驟與預期 |
|---|---|---|
| 01 | 01 | 同一輸入執行腳本兩次 → 輸出逐位元相同。中斷網路後編譯、測試、執行 `ommd auth login` 選單 → 全部正常 |
| 02 | 02 | 輸入加入未核准的 `new-reseller` → 不列入，腳本輸出其 id。把 `zai-coding-plan` 同時放入核准與排除清單 → 腳本失敗。產物中搜尋 25 個排除 id → 0 筆 |
| 03 | 03 | 輸入分別含不支援工具、`deprecated`、未支援協定、端點主機不同的模型 → 都不在產物中 |
| 04 | 04、06 | 輸入的 `baseURL` 改為 `http://example.com/v1` → 腳本失敗。金鑰清單加入未確認的 `ACME_REGION` → 腳本失敗。產物中搜尋 `AWS_REGION`、`CLOUDFLARE_ACCOUNT_ID` → 0 筆 |
| 05 | 07 | 發行檔含 MIT 全文與著作權聲明；`ommd doctor` 顯示資料日期與來源 |
| 06 | 08、09 | 選單順序為 moda、已查證、本機軟體，最後是收合的「其他供應商（未經 ommd 查證）」，展開前不列出其中任何供應商；選取後展開，每列都有標示。未展開時輸入未查證供應商的名稱 → 找得到，並有標示 |
| 07 | 10 | 已查證、未查證各一個，分別以 TTY 與 stdin 登入 → 讀取金鑰之前已輸出主機名稱與去向說明；未查證者另有警語；stdin 模式的說明在 stderr，且不等待確認 |
| 08 | 12、14、17 | 連線 `acme`（注入的型錄）後執行 `--model acme/m1` → 請求送到 stub，帶正確金鑰，沒有查詢 `/models`；登入過程中 stub 收到 0 個請求 |
| 09 | 11、14 | 只設 `ACME_KEY` 而沒有連線，`--model acme/m1` → 送往 moda，不含該值。選「使用環境變數」後 → 送往 acme；憑證檔與設定檔中搜尋該值 → 0 筆 |
| 10 | 14 | 使用者層 `"acme": {}` 加 `ACME_KEY` → 可用。專案層寫 `"acme": {}`，資料夾已信任 → 仍送往 moda，並依 FR-323-03 警告 |
| 11 | 14 | 使用者層 `acme` 寫 `baseURL` 指向 stub B，沒寫 `env` → 請求只送到 B，不帶 `ACME_KEY` 的值；上下文長度取自型錄 |
| 12 | 15 | 以主機 A 登入後，注入主機為 B 的型錄 → 報錯並列出 A 與 B，B 收到 0 個請求；重新登入後可用。改以使用者層 `baseURL` 指向 B 重測 → 相同。同一主機改連接埠 → 要求重新登入；只改路徑 → 不要求。協定由 `https` 改為 `http` 以單元測試驗證 |
| 13 | 16 | 型錄單價 input 2、output 12，輸入 1M、輸出 1M → `total_cost_usd` 為 14，`costBasis` 為 `list`。設 `modelPricing` → 改用該值與 `managed`。型錄沒有價格 → `unknown`。有 200k 分級時，輸入 199k 與 201k 分別用不同單價 |
| 14 | 17 | 連線一個供應商後 `--list-models` → 只多出該供應商的模型，stub 收到 0 個請求 |
| 15 | 13 | `ollama` 登入接受預設網址、金鑰留空，stub 在該位址 → 列出 stub 的模型，請求沒有 `Authorization`。stub 關閉 → 仍儲存並說明。網址改為 `http://192.0.2.1/v1` → 拒絕。選擇之前 stub 收到 0 個請求 |
| 16 | 18 | 設 `ACME_KEY`、`HF_TOKEN`，以環境變數連線 `acme` → Bash 收不到 `ACME_KEY`，收得到 `HF_TOKEN`。改為貼上金鑰連線 → 兩個都收得到 |
| 17 | 19 | `auth status` 含主機、方法與查證狀態，不含金鑰；登出後 `acme/m1` 送往 moda |
| 18 | 20 | 只設 `ANTHROPIC_API_KEY=<假值>`，使用者層 `providers.anthropic.env` 列出它 → 使用 moda 模型時，moda 收到的請求不含該值。對照：沒有定義 `anthropic` → 依 REQ-184 FR-184-08 |
| 19 | NFR-01～03 | 沒有連線時，請求與修改前相同；比較修改前後的執行檔大小；測量首次載入時間 |
| 20 | NFR-05 | 注入名稱含 ESC 序列的供應商 → 選單與 `auth status` 的輸出沒有該序列 |
| 21 | 21 | `docs/usage.md` 含 FR-325-21 的每一項；範例以 stub 實跑可用 |

**實機驗收：** 以本機 Ollama 驗證範本。其他供應商需要付費帳號，標為未實測，不擋合入。

# 裁決紀錄
**PM 2026-12-24：** OQ-1、OQ-3～OQ-5 照建議採用。OQ-2 採用「列出但預設收合」（FR-325-08）。

| OQ | 項目 | 說明與建議 |
|---|---|---|
| OQ-1 | 「已查證」的第一版名單 | 見附錄，18 項。**建議：** 採用。Mistral 的條款限制把 Vibe 整合進提供給第三方的產品，一般 API 沒有這項限制，仍列入。 |
| OQ-2 | 是否列出未查證的供應商 | 可用的供應商大多屬於這一組，並包含許多轉售商。**建議：** 依 PM 條件列出並標示，排在最後。若認為風險過高，可改為只有輸入完整 id 才能選到。 |
| OQ-3 | 環境變數不自動連線 | OpenCode 看到變數就自動連線。ommd 依 FR-323-07 不這樣做。**建議：** 維持，以 FR-325-11 的選項與 `"openai": {}` 代替。 |
| OQ-4 | `ANTHROPIC_API_KEY` | 使用者 2026-12-06 決定不新增讀取 `ANTHROPIC_*`，而且現行舊名後備會把它送往 moda。**建議：** 採用 FR-325-20。 |
| OQ-5 | 快照更新頻率 | **建議：** 每次切 release 分支前手動更新一次，另開 PR，審查新增、移除與主機變更的清單。 |

# 分批建議
| 批 | 內容 |
|---|---|
| 1 | 產生腳本、快照、授權、篩選（FR-325-01～07） |
| 2 | 選單、登入、本機範本（FR-325-08～13）、連線與解析（FR-325-14、15、17～20）、說明文件 |
| 3 | 價格（FR-325-16） |

第 2 批合入前，型錄不影響任何行為。`openai`、`xai` 只提供 Responses，須等 REQ-323 第 2 批；Anthropic 協定的供應商須等 REQ-326。

# 不在範圍
連網更新型錄、瀏覽器登入、網址變數（SA-374）、閘道清單與價格的即時查詢（SA-372）、使用者自訂價格（SA-371）、語音與影像模型。

# 附錄：第一版「已查證」名單
查閱日期 2026-12-24。只讀公開文件，沒有登入或送出請求。順序即選單順序。

| id | 依據 |
|---|---|
| `openai` | SA-365 [O3]、https://openai.com/policies/services-agreement/ |
| `anthropic`（REQ-326） | https://code.claude.com/docs/en/legal-and-compliance.md 、https://platform.claude.com/docs/en/api/overview.md |
| `google` | https://ai.google.dev/gemini-api/terms 、https://ai.google.dev/gemini-api/docs/openai 。須年滿 18 歲，部分地區只能用付費服務 |
| `xai` | SA-365 [X2][X3]、https://docs.grok.com/developers/quickstart.md 。官方文件的主機是 `api.grok.com`，`baseURL` 用 `https://api.grok.com/v1`，不用 OpenCode 原始碼中的 `api.x.ai` |
| `openrouter` | https://openrouter.ai/terms 、https://openrouter.ai/docs/api_reference/authentication.md 。禁止轉售 |
| `groq` | https://console.groq.com/docs/legal/services-agreement 第 3.1 節、https://console.groq.com/docs/openai |
| `mistral` | https://legal.mistral.ai/terms/commercial-terms-of-service 第 2 節、https://docs.mistral.ai/api |
| `deepseek` | https://cdn.deepseek.com/policies/en-US/deepseek-open-platform-terms-of-service.html 、https://api-docs.deepseek.com/ |
| `kimi-code-plan-global`、`kimi-code-plan-cn` | https://www.kimi.com/code/docs/en/benefits.html |
| `minimax-coding-plan`（REQ-326） | https://platform.minimax.io/docs/m-plan/faq.md |
| `stepfun-ai-step-plan` | https://platform.stepfun.ai/docs/en/step-plan/overview |
| `umans-ai`、`umans-ai-coding-plan` | https://app.umans.ai/offers/code/docs |
| `cline-pass` | https://docs.cline.bot/getting-started/clinepass.md |
| `ollama`、`vllm`、`lmstudio` | 使用者自己執行的軟體，放在本機軟體組 |

# 變更紀錄
- 2026-12-24：依 PM 裁決，未查證供應商預設收合（FR-325-08、AC-06），金鑰綁定協定、主機與連接埠（FR-325-15、AC-12），FR-325-20 改為引用 REQ-184 FR-184-08。
- 2026-12-24：初版（SA-369）。
