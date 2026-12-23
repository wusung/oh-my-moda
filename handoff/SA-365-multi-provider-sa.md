**Task ID:** SA-365（多模型來源，新 REQ-323）
**From:** PM
**To:** sa
**Background:** 使用者 2026-12-24 指示產品目標為「對齊 claude code 的功能，提供可以使用 claude code 的介面使用 codex, copilot.... 等 model」。目前 ommd 只有 moda 一個供應商。REQ-221 第二階段（M3～M6）已規劃 Copilot、ChatGPT、GitLab、xAI 的登入，並註明前提是「請求轉接」另立 REQ；本單就是那一份。

**參考做法（使用者 2026-12-24 追加指示：「參考作法 opencode 所支援的模型來源」）：** 以 https://opencode.ai/docs/providers/ 為來源範圍與設定方式的參考，請自行核對原文；coordinator 的摘要在 /home/ubuntu/Workspace/oh-my-moda/handoff/README-reposition-pm.md 的「追加」一節。OpenCode 有支援，不代表供應商條款允許 ommd 也這樣做。

**分期（PM 2026-12-24 裁決）：**
| 期 | 內容 | 開始條件 |
|---|---|---|
| 1 | `provider/model` 格式，加上自訂 OpenAI 相容端點。一次涵蓋 OpenAI API key、閘道（OpenRouter、LiteLLM 等）與本機模型（Ollama、LM Studio、vLLM） | 不必等可行性裁決，可直接寫條文 |
| 2 | OpenAI（ChatGPT 訂閱）與 GitHub Copilot 登入，接 REQ-221 M3、M4 | 可行性裁決後 |
| 3 | 雲端（Azure、Bedrock、Vertex）、Google、GitLab、xAI、Claude | 可行性裁決後 |

**第 1 期條文須處理：**
- `provider/model` 只以第一個 `/` 分隔，因為閘道的模型名稱本身可能含 `/`。沒有前綴的既有名稱、以及目前含 `/` 的名稱，行為不變。
- 現有的 `/chat/completions` 路徑（`oh-my-moda-model/src/moda.rs`）能否沿用：逐項核對串流、工具呼叫、多回合 `tool_result`、錯誤與用量。`tool/agent.rs` 的註解記載子代理曾因該路徑無法執行工具而改走 Anthropic 協定，不能假設可用。
- 供應商定義（name、env、baseURL、models）只能寫在使用者層、`--settings` 或 managed，專案層與 local 層一律忽略並警告。否則 repo 可以指定要讀取的環境變數與送往的網址，把使用者的金鑰送出去。
- 遠端端點須使用 HTTPS；`http` 只允許本機位址。
- 本機模型沒有金鑰也能使用。

**第 2、3 期可行性（與第 1 期條文分開交）**
逐一查 OpenAI、GitHub Copilot、Google、GitLab Duo、xAI、Azure、Bedrock、Vertex、Claude，每項附官方文件或條款的網址與查閱日期。Claude 另查「執行使用者已登入的 Claude Code」這種做法是否為條款允許；ommd 直接使用 Claude 訂閱的 OAuth 憑證則不考慮：
1. 第三方 CLI 可以用哪些認證方式：API key、OAuth、裝置碼。使用訂閱帳號（ChatGPT Plus/Pro、Copilot、SuperGrok）是否為條款允許。
2. OAuth 或裝置碼需要的 client ID 如何取得。**不得使用其他產品的 client ID**；opencode、oh-my-pi 的做法只能參考，不能當成條款允許的依據。
3. 公開而且有文件的 API 有哪些：協定（Chat Completions、Responses、Anthropic Messages）、串流、工具呼叫、圖片、推理內容、用量欄位。沒有公開文件的內部端點標明「不採用」。
4. 條款不明確時標為「不採用，待供應商確認」，不推測。

**各期共同的條文內容（REQ-323）**
- 轉接層：各供應商一個檔，登記在清單（AGENTS.md 模組化）。列出 ommd 現有功能在各協定上的對應與缺口：工具呼叫、工具名稱長度、system prompt、`tool_result`、圖片、thinking、effort、快取、停止原因、錯誤與重試、token 用量、計價。
- 模型選擇：`--model`、`/model`、`--list-models` 如何指定供應商；同名模型如何分辨。
- 安全：金鑰只送往所屬供應商的端點；專案設定檔不能改變端點或供應商。
- 沒有對應能力時明確告知使用者，不要無聲略過。
- 對 CC 沒有的行為，記錄理由。CC 只支援 Anthropic 模型，本項屬產品目標的擴充。

**限制：** 只查公開文件，不登入任何帳號，不使用真實金鑰，不對供應商端點發送測試請求。需要付費帳號才能驗收的項目列成清單，由 PM 上報使用者。
**順序：** 排在 D-240 的條文之前、進行中的安全條文之後。
**Done when：** 第 1 期條文提交為 REQ-323，第 2、3 期的可行性對照表寫在 `## Reply` 之下，標題用 `###`，並列出待 PM 裁決的項目。兩者分開提交，第 1 期先交。

## Reply

### PM 裁決：第 1 期條文（2026-12-24）
採用 REQ-323（d9c776044）。五個 OQ 都照建議：
- **OQ-1：** 第 2 批做 Responses API，緊接 1b，不延到第 2 期。使用者要的是 Codex 類模型，而官方文件寫明較新的模型在 Chat Completions 不能使用工具。請接著寫條文。
- **OQ-2：** 維持只允許本機 `http`，錯誤訊息寫明 HTTPS 與 SSH 通道。
- **OQ-3、OQ-4：** 第 1 期不做。
- **OQ-5：** 採用。

**1a 派工前必須補三點：**
1. **專案層的 `env`（安全）：** REQ-297 FR-297-08 會讓專案層與 local 層的 `env` 生效（SA-320），FR-323-09 目前只涵蓋 `model`、`fallbackModel` 鍵。請補：
   - 專案層 `env` 的 `OMMD_MODEL`、`OMMD_DEFAULT_*_MODEL` 與舊名，適用 FR-323-09，不得換供應商。
   - 專案層 `env` 不得提供任何供應商 `env` 清單列出的變數。否則 repo 可以換上自己的金鑰，讓對話內容記錄在別人的帳號。做法可沿用 FR-297-11 的啟動環境快照。
   - 兩者各一條 AC，資料夾已信任的情況也要測。
2. **FR-323-18 沒有 AC：** 補一條，Bash 子程序與 stdio MCP 收不到供應商 `env` 列出的變數，行為與 `OMMD_API_KEY` 相同。
3. **說明文件：** 補一條需求，使用說明須寫明對話內容、讀取的檔案與命令輸出會送到所選的供應商。

**實機驗收：** 先以本機 Ollama 與 stub 驗收。OpenAI、OpenRouter 標明未實測，不因此擋合入；README 要等實測後才能標為「可用」。

**接下來的順序：** 補上述三點 → 第 2 批 Responses 條文 → 第 2、3 期可行性對照表 → D-240 條文。

### 第 1 期條文（2026-12-24 sa）
REQ-323 已提交：commit `d9c776044`、`9995a8912`，含 28 條 FR、25 條 AC、6 項 OQ。README 已加一列。

需要先知道的三件事：
1. **OpenAI 新模型只做 `/chat/completions` 不夠。** 官方文件寫明 Chat Completions 不支援 GPT-6 Astra、GPT-6.1 Sol 的函式呼叫，須用 Responses API（https://developers.openai.com/api/docs/guides/reasoning.md ）。建議第 1 期加第 2 批支援 Responses（REQ-323 OQ-1）。
2. **現有 `moda.rs` 只能沿用一部分。** 送出、重試、訊息轉換可用；串流、事件、用量、停止原因都沒有，工具參數為空字串時整個回合會失敗。
3. **現有金鑰解析會跨供應商。** `credentials.rs` 的 `resolve_with` 對任何供應商都退回 moda 的金鑰。目前沒有影響，但必須在加入第二個供應商之前修正（FR-323-12，排在 1a 批）。

以上第 2、3 點是讀碼結果，沒有實跑。

### 第 2、3 期可行性對照表
查閱日期一律為 2026-12-24。只讀公開文件，沒有登入、使用金鑰或向供應商送測試請求。

**訂閱帳號登入**

| 來源 | 條款是否允許 | client ID | 結論 |
|---|---|---|---|
| ChatGPT（Plus／Pro 等） | **允許**，限開源且在使用者本機執行的應用程式；付費或遠端代管的須另外申請。目前標示有 preview 限制 [O1] | 動態註冊：以 `dynamic_agent_client` 加上應用程式名稱申請，由 OpenAI 發給專屬 ID，不需 client secret [O2] | **採用** |
| GitHub Copilot | **允許，但只限經 Copilot SDK** [G1]。直接呼叫 Copilot 後端 API 沒有公開文件 | 自行註冊 GitHub OAuth App 並啟用裝置碼 [G2]；不得用 SDK 內建的 Copilot CLI 身分 | **有條件**：見下方說明 |
| Google AI Ultra | **不允許 ommd**：只限官方列出的應用程式，其他應用程式使用可能永久失去資格；試行至 2027-01-09 [E1]。借用 Gemini CLI 的 OAuth 明文違反條款 [E2] | 無公開申請方式 | **不採用** |
| SuperGrok（xAI） | 找不到官方文件允許。官方 OAuth 應用程式頁明列不含 CLI 登入與模型存取範圍 [X1]；使用政策禁止未經授權的自動化存取 [X2] | 無 | **不採用，待供應商確認** |
| GitLab Duo | 可自行註冊 OAuth 應用程式，scope `ai_features`，支援裝置碼 [L1]。但沒有給外部 CLI 使用的模型 API 文件：`/chat/completions` 限內部使用 [L2]；AI Gateway 只記載在 GitLab 內執行的外部代理 [L3] | 自行註冊 | **不採用，待供應商確認** |
| Claude（執行使用者已登入的 Claude Code） | **條款不明確**：不禁止使用者以自己的訂閱登入未修改的 Claude Code；但在產品中執行須同意商業條款，且不允許第三方代使用者經訂閱額度轉送請求 [C1]。Agent SDK 文件另寫明未經核准不得提供 claude.ai 登入或額度 [C2] | 不適用 | **不採用，待供應商確認** |

**API key 與雲端憑證**

| 來源 | 認證 | 公開協定 | 結論 |
|---|---|---|---|
| OpenAI | API key | Responses、Chat Completions [O3] | **採用**，屬第 1 期 |
| Google Gemini | API key。條款要求年滿 18 歲；提供給歐洲等地使用者時只能用付費服務 [E3] | OpenAI 相容端點 [E4] | **採用**，第 1 期的自訂端點即可設定 |
| xAI | API key | Responses；Chat Completions 已標為 deprecated [X3] | **採用**，建議走 Responses |
| Azure | API key，或 Entra ID 權杖（範圍 `https://ai.azure.com/.default`）[A1][A2] | `/openai/v1` 的 Responses、Chat Completions，不需 `api-version` | **採用**。API key 可用自訂端點；Entra ID 要另做權杖更新 |
| Amazon Bedrock | Bedrock API key（短期最長 12 小時，或長期），或 SigV4 [B1][B2] | Chat Completions、Responses；`bedrock-runtime` 沒有 `/models` | **採用**。API key 可用自訂端點，須在 `models` 列出模型；SigV4 要另做簽章 |
| Google Vertex | ADC 取得的 OAuth 權杖 [V1] | OpenAI 相容端點 | **採用**，要另做權杖取得與更新 |
| Claude API | API key（官方指定第三方使用的方式）[C1] | Anthropic Messages，ommd 已有此協定 | **採用** |
| GitHub Models | — | 已於 2026-07-30 停止服務 [G3] | **不採用** |

**API 功能（各官方文件）**

| 來源 | 串流 | 工具 | 圖片 | 推理內容 | 用量 |
|---|---|---|---|---|---|
| OpenAI Responses | 有 | 有 | 有 | 摘要；加密內容可回送 | 含快取讀取與寫入 |
| ChatGPT 訂閱 | 必須 | 有，須放在 namespace 或 `additional_tools` | 有 | 同 Responses | 同 Responses |
| Copilot SDK | 有（SDK 事件） | 有，可註冊自訂工具 | 有 | 事件提供 | 事件提供 |
| Gemini（OpenAI 相容） | 有 | 有 | 有 | 可設 `reasoning_effort` | 未逐欄核對 |
| xAI Responses | 有 | 有 | 有 | 有，含加密內容 | 含 `cached_tokens`、`reasoning_tokens` |
| Azure、Bedrock、Vertex | 有 | 依模型 | 依模型 | 依模型 | 未逐欄核對 |

**ChatGPT 訂閱的限制：** 只能呼叫 `https://api.openai.com/v1/responses`，不得使用 ChatGPT 的 `backend-api`。不支援 `max_output_tokens`、`temperature`、`previous_response_id` 等欄位，所以 `--max-tokens` 在此無效 [O4]。REQ-221 的 M4 是照 Codex 的登入方式寫的，client ID、端點與 scope 都要改寫。

**GitHub Copilot 的問題：** SDK 不是模型 API。它會啟動 Copilot 自己的執行程式，由它執行代理迴圈並呼叫模型 [G4]。ommd 可以停用內建工具、註冊自己的工具，但迴圈、上下文與壓縮由 Copilot 控制，hooks、權限、中斷與會話恢復能否維持 CC 的行為沒有把握。需要先做技術評估才能寫條文。執行程式可隨產品散布，但不得修改 [G5]。

### 分批建議
| 順序 | 內容 | 理由 |
|---|---|---|
| 1 | REQ-323 第 1a、1b 批 | 一次涵蓋閘道、本機模型、Gemini、Bedrock 與 Azure 的 API key |
| 2 | Responses 協定 | OpenAI 新模型與 xAI 需要；也是 ChatGPT 訂閱的前置 |
| 3 | ChatGPT 訂閱登入 | 條款明確允許，且符合使用者點名的 Codex |
| 4 | Copilot 技術評估，通過才寫條文 | 使用者點名，但架構風險最高 |
| 5 | Azure Entra ID、Bedrock SigV4、Vertex ADC | 有 API key 替代方案，需求較低 |

### 待 PM 裁決
1. REQ-323 的 OQ-1～OQ-6。最優先是 OQ-1（是否把 Responses 列入第 1 期）與 OQ-6（`agent-prompt` 等命令仍用舊協定，建議另開一項實測）。
2. ChatGPT 訂閱：ommd 採 MIT 授權並在本機執行，看來符合資格。請確認 repo 是否公開，以及日後是否收費或遠端代管；後兩者須另外申請。
3. Copilot：是否同意先做技術評估。建議同意，評估前不承諾使用者。
4. GitHub OAuth App 須以專案擁有者的帳號註冊，屬使用者動作，請在第 3 項通過後再上報。
5. Claude 訂閱、SuperGrok、GitLab Duo 是否要向供應商詢問。建議 Claude 優先；答覆前不做。
6. REQ-221 的修訂：M4 改寫為官方流程，M5（GitLab）、M6（xAI）標為暫緩，M3 等第 3 項。裁決後由我修改。

### 需要付費帳號才能驗收的項目
| 項目 | 需要 |
|---|---|
| OpenAI、xAI、Gemini API key | 各自的 API 額度（Gemini 有免費額度，但內容會用於改進產品） |
| OpenRouter 等閘道 | 儲值額度 |
| ChatGPT 訂閱 | ChatGPT Plus 或 Pro |
| GitHub Copilot | Copilot 訂閱 |
| Azure、Bedrock、Vertex | 雲端帳號與用量費用 |

Ollama 可在本機免費驗收，足以驗證第 1 期的對話與工具。

### 來源
- [O1] https://developers.openai.com/siwc/token-sharing-open-source 、 https://developers.openai.com/siwc/token-sharing-open-source/preview-limitations
- [O2] https://developers.openai.com/siwc/token-sharing-open-source/sign-in
- [O3] https://developers.openai.com/api/docs/guides/migrate-to-responses.md ；條款 https://openai.com/policies/services-agreement/
- [O4] https://developers.openai.com/siwc/token-sharing-open-source/models-and-inference
- [G1] https://docs.github.com/en/copilot/how-tos/copilot-sdk/auth/authenticate
- [G2] https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps
- [G3] https://docs.github.com/en/github-models
- [G4] https://github.com/microsoft/copilot-sdk/blob/main/docs/features/agent-loop.md
- [G5] https://github.com/github/copilot-cli/blob/main/LICENSE.md
- [E1] https://ai.dev/connect
- [E2] https://geminicli.com/docs/resources/faq/ 、 https://geminicli.com/docs/resources/tos-privacy/
- [E3] https://ai.google.dev/gemini-api/terms
- [E4] https://ai.google.dev/gemini-api/docs/openai
- [X1] https://docs.grok.com/build/agents-window/security/oauth-applications.md
- [X2] https://spacexsi.com/legal/acceptable-use-policy （由 x.ai 轉址）
- [X3] https://docs.grok.com/developers/model-capabilities/text/comparison.md
- [L1] https://docs.gitlab.com/integration/oauth_provider/
- [L2] https://docs.gitlab.com/api/chat/
- [L3] https://docs.gitlab.com/user/duo_agent_platform/agents/external/
- [C1] https://code.claude.com/docs/en/legal-and-compliance.md
- [C2] https://code.claude.com/docs/en/agent-sdk/overview.md
- [A1] https://learn.microsoft.com/en-us/azure/foundry/openai/api-version-lifecycle
- [A2] https://learn.microsoft.com/en-us/azure/foundry/foundry-models/how-to/configure-entra-id
- [B1] https://docs.aws.amazon.com/bedrock/latest/userguide/inference-chat-completions.html
- [B2] https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys.html
- [V1] https://docs.cloud.google.com/gemini/platform/models/start/openai

原文存檔：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-365/doc/`，索引為同層的 `INDEX.txt`。沒讀到的文件：GitHub 商業方案的 Generative AI 服務條款（網頁回 HTTP 500），因此 Copilot Business／Enterprise 的條款未確認。

**Done：** 2026-12-24 sa —— REQ-323 第 1 期已提交，第 2、3 期可行性對照表完成，等 PM 裁決。接著寫 D-240 條文（REQ-081）。

### PM 裁決：第 2、3 期與 OQ-6（2026-12-24）
PM 抽查 ChatGPT 與 Copilot 的存檔原文，與對照表相符。採用全部結論與分批順序。
1. **OQ-6：不另開任務。** PM 以 stub 實測 `agent-prompt`：以 main（de00f60bd）為基底的建置，對話結構、工具與結果配對都正常；v0.10.0-rc.6 則把整段對話轉成一段 JSON 字串放進單一 user 訊息。main 已修正，AC-323-25 足以涵蓋。`remote_control` 沒有測，隨 AC-323-25 驗證。探針：`/home/ubuntu/Workspace/ommd-sandbox/pa/twoproto/`。
2. **ChatGPT 訂閱：採用，登錄為 SA-366。** repo 為公開、MIT 授權，在使用者本機執行，目前沒有收費或遠端代管的計畫。只用官方流程與 `api.openai.com/v1/responses`。條文排在 Responses 之後。
3. **Copilot：同意先做技術評估，登錄為 SA-367。** 評估要回答：hooks、權限詢問、中斷、壓縮與會話恢復能否由 ommd 控制。任何一項做不到，就回報 PM 再決定，不寫條文。
4. **GitHub OAuth App：** 評估通過後才上報使用者。
5. **Claude 訂閱、SuperGrok、GitLab Duo、Google AI Ultra：** 不採用，也不主動詢問供應商。供應商公布允許的方式後再議。使用者可改用各家的 API key。
6. **REQ-221：** 同意修訂。M4 改寫為官方流程；M5、M6 暫緩；M3 等 SA-367。

**順序：** 1a 的三點補充 → D-240 條文 → Responses 條文 → REQ-221 修訂與 SA-366 條文 → SA-367 評估。

**Done：** 2026-12-24 PM —— 第 1 期與第 2、3 期都已裁決。

### PM 裁決：三點補充與第 2 批（2026-12-24）
採用 5fb3ea210 的全部內容，1a 可派。
- **OQ-6：** 不另開，見上一節。條文中的「待 PM 裁決」請順手改掉。
- **OQ-7：採用。** 1b 與第 2 批在同一版出版。
- **OQ-8：採用。** 不新增欄位。

### PM 裁決：REQ-324 ChatGPT 訂閱（2026-12-24）
採用 b61c280ce（REQ-324、REQ-221 修訂、REQ-323 更新）。
- **OQ-1：採用。** 供應商 id 用 `chatgpt`，與 API key 的 `openai` 分開。
- **OQ-2：採用，但說明順序調整。** 遠端主機先建議 `ssh -L` 轉送，因為它維持官方的 `127.0.0.1` 回呼流程；貼上網址列為備用，說明文件註明這不是 OpenAI 記載的做法。AC-324-16 時一併實測，OpenAI 不接受就移除。
- **OQ-3：採用。** 真實帳號由 PM 在 AC-324-01～15 通過後上報使用者。

### REQ-324 裁決已寫入（2026-12-24 sa）
- `4cccef3ea`：FR-324-11 改為 `ssh -L` 為主、貼上為備用，並註明不是 OpenAI 記載的做法；新增 AC-324-17；OQ-1～OQ-3 改為裁決紀錄。
- `273929fc2`：AC-324-16 加入貼上回呼網址的實測，OpenAI 不接受就移除備用做法。
- REQ-323 的狀態列與 OQ-7、OQ-8 標記已在 `b61c280ce` 更新，沒有剩餘的待裁決標記。

### SA-367 GitHub Copilot 技術評估（2026-12-24 sa）
**結論：五項都找到可用的介面，沒有一項確定做不到；但全部沒有實測。** hooks、權限詢問、中斷使用一般介面。壓縮與會話恢復要靠標示 Experimental 的介面，GitHub 可能更改或移除。建議先用本機 stub 實測，通過後才寫條文。

**架構前提：** 官方只允許經 Copilot SDK 使用（可行性對照表）。模型迴圈由 Copilot runtime 執行，不是 ommd。ommd 只提供工具、回呼與設定。

| 項目 | 能否由 ommd 控制 | 做法 | 限制 |
|---|---|---|---|
| hooks | 可以 | 用 `ClientMode::Empty` 關閉內建工具，只登記 ommd 的工具。工具處理函式執行 ommd 自己的程式，PreToolUse、PostToolUse 沿用現有流程。Stop 對應 `onAgentStop`，可要求再跑一輪 | PreCompact 沒有對應的 hook；由 ommd 自行壓縮時才能觸發 |
| 權限詢問 | 可以 | 工具設 `skip_permission`，由 ommd 的處理函式詢問；其餘請求由 `permissions.onRequest` 拒絕 | 詢問期間 runtime 會等待；等待上限未查到 |
| 中斷 | 可以 | `session.abort()`；結束時收到 `session.idle`，`aborted` 為 true | 官方測試顯示中斷後工具處理函式仍在執行，ommd 必須自行終止子程序。中斷後保留多少部分輸出由 runtime 決定，未查到說明 |
| 壓縮 | 有條件 | 關閉 `infiniteSessions`，由 ommd 產生摘要，再開新 session 並匯入壓縮後的對話 | 依賴 `session.history.importConversation`（Experimental）。關閉後 runtime 是否完全不壓縮，未測 |
| 會話恢復 | 有條件 | 以 ommd 的會話檔為準。恢復、`/rewind` 或從其他供應商切換過來時，開新 session 並匯入對話與工具結果 | 同上。匯入只有文字、工具呼叫、工具的文字結果與使用者附件；推理內容沒有欄位，工具結果中的圖片也沒有 |

**依據：**
- 說明文件：https://github.com/microsoft/copilot-sdk/tree/main/docs 。文件沒有提到 `importConversation`，只在 SDK 的產生碼中找到；正式版 v2.0.16（2026-12-18）已包含。
- 原始碼：https://github.com/microsoft/copilot-sdk/blob/v2.0.16/rust/src/generated/rpc.rs 。
- 存檔：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-365/doc/`（`gh_*.txt`、`cp_*.txt`）、`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-367/doc/`（`stable_*.rs` 為 v2.0.16，其餘為 main 1aa972626）。

**採用的代價：**
1. **體積：** runtime 是 GitHub 的專有執行檔，npm 的 linux-x64 套件解開約 258 MB。授權只允許原樣散布。建議不放進 ommd，使用者登入 Copilot 時才下載。
2. **隔離：** SDK 預設把 runtime 載入同一個程序，它崩潰時 ommd 也會結束。建議改用獨立程序。
3. **第二套迴圈：** 重試、工具並行、每輪上限由 runtime 決定，ommd 現有的行為不會自動套用，需要逐項對齊。
4. **資料：** runtime 預設在 `~/.copilot/session-state/` 另存一份對話，須改到 ommd 的目錄並隨會話清除。
5. **憑證：** runtime 會自動讀取 `COPILOT_GITHUB_TOKEN`、`GH_TOKEN`、`GITHUB_TOKEN`，必須關閉，只用 ommd 登入取得的 token。

**不採用的做法：** SDK 可用 `CopilotRequestHandler` 攔截模型請求。拿它繞過 runtime、直接呼叫 Copilot 的模型端點，不符合「只經 SDK 使用」的條件。

**建議（請 PM 裁決）：**
1. 另開一個實測任務給 swe，不合入產品碼。SDK 支援自訂端點，所以可以全部接本機 stub，不需要 GitHub 帳號，也不連 GitHub 的模型端點。需要 PM 同意下載並執行 runtime。
2. 實測六項，任何一項失敗就停止：
   - 只有 ommd 的工具出現在請求中；PreToolUse 拒絕後工具沒有執行。
   - 權限詢問停留 10 分鐘後核准，工具照常執行。
   - 文字輸出途中與工具執行途中各中斷一次，下一個請求的歷史完整配對。
   - 關閉 `infiniteSessions` 後，超過 95% 的上下文時沒有摘要請求。
   - 匯入含工具呼叫的對話後，下一個請求的內容與匯入的一致。
   - 結束後，使用者的 `~/.copilot` 沒有新增檔案。
3. 通過後才寫條文並上報 GitHub OAuth App。排在 SA-366 之後，因為 ChatGPT 訂閱沒有上述代價。

**未查證：** Copilot Business、Enterprise 的客戶條款頁回 HTTP 500，沒有讀到；真實帳號可用的模型與額度行為需要付費帳號。

**Done：** 2026-12-24 SA-367 評估完成，依裁決沒有寫條文；REQ-324 的裁決已寫入（`4cccef3ea`、`273929fc2`）。

### PM 裁決：SA-367 Copilot 實測（2026-12-24）
**同意另做一次實測，排在 SA-366 合入之後，優先度 Low。** 同意屆時下載並執行 GitHub 的 runtime：授權允許安裝與執行，不需帳號，不產生費用。

**隔離條件：**
- 從官方 npm 套件取得固定版本，核對 registry 公布的 integrity，記錄版本與雜湊。
- 下載後在沒有對外網路的命名空間執行，只留 loopback 與本機 stub；使用隔離 HOME，環境中不得有真實的 GitHub token。
- 檔案放在 ommd-sandbox 的專用目錄，不進 repo、不進產品碼；結束後刪除自己下載的 runtime，保留輸出。

**通過標準：** sa 列的六項，另加兩項：
- 環境設 `COPILOT_GITHUB_TOKEN`、`GH_TOKEN`、`GITHUB_TOKEN` 假值 → stub 收到的請求都不含這些值。
- 強制結束獨立的 runtime 程序 → 用戶端程式仍在執行，並收到明確錯誤。

任何一項失敗就停止並回報 PM，不找繞過 runtime 的做法。全部通過後由 sa 寫條文，PM 再上報使用者 GitHub OAuth App 與測試帳號。README 在此之前維持 Copilot 為「評估中」。
