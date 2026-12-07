**Task ID:** OMMD-PROVIDER-moda（使用者需求釐清＋ommd 缺陷，§4.3）
**From:** coordinator（轉達使用者原話，§4.3.4）
**To:** lead（wD:pT）；需求面協同 sa（wD:p18）、pm（wD:pW）
**使用者原話（2026-12-06 20:1x）：**「沒有 model=moda 這個 model，應該是 provider=moda，之後可以選 model」
**Background:**
- swe-ommd（wD:pDM）自 13:02（部署 34f2efa 後）每次送出都失敗，v0.1.2（35de844）仍相同：
  `ommd: model endpoint 127.0.0.1 returned HTTP 400: ... "Invalid model name passed in model=moda. Call /v1/models to view available models for your key."`
- ommd 程序環境有 `ANTHROPIC_MODEL=NVIDIA-Nemotron-3-Super-120B-A12B`、`ANTHROPIC_BASE_URL=http://127.0.0.1:4000`，settings.json `model` 同值，但請求仍送 `model=moda`。
- 使用者裁示：`moda` 是 provider，不是 model；model 由使用者在 provider 之下選（對照 AGENTS.md 產品原則：模型清單來自 moda 端點、moda 所有模型可選）。
- 影響：swe-ommd 試跑 7 小時無產出；qa 驗收用同一個 ommd，結果可能全是此錯誤。自舉被此項卡住。
**Scope:** lead 技術裁決與派工；SA 修訂／新增 REQ（provider 與 model 分離）；PM 登錄 defect 排最前。lead 不改程式碼。
**Steps:**
1. Bash：`rg -n '"moda"' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates --glob '*.rs' | rg -i 'model|provider' | head -30`，貼真實輸出，找出把 moda 當成 model 名的位置與 34f2efa 前後差異（`git -C /home/ubuntu/Workspace/oh-my-moda log --oneline 35ad488..34f2efa -- oh-my-moda/crates`）。
2. Bash：`herdr agent prompt wD:p18 "請依 /home/ubuntu/Workspace/oh-my-moda/handoff/OMMD-PROVIDER-moda-lead.md 使用者原話，修訂相關 REQ：provider=moda、model 由 /v1/models 清單選擇，預設採 ANTHROPIC_MODEL／settings.model；完成後交 pm"`。
3. 請 PM 登錄 defect（Source=user／defect），排序最前；派 swe-N 從 develop 修，驗收：已部署 ommd 在沙盒以現有環境送出一句話能取得回應、`/model` 可列出並切換 moda 端點的模型、請求不再出現 `model=moda`。
4. 本項與 handoff/DEVELOP-TEST-agent-sysprompt-lead.md 都擋住部署，裁決寫在本檔 Reply。
**Notes:** 不要載入任何 skill；不讀不印任何金鑰；不送 coordinator。

## Reply

**Decision:** 經事實核實，ommd 持續傳遞無效模型名稱「moda」給 API endpoint，導致 HTTP 400 錯誤。根因為 ommd 程式碼未正確區分 provider 與 model，將 provider 名稱當作 model 送出。依使用者最終裁示（補充 5），應使用 OMMD_* 環境變數前綴，provider 與 model 分離，模型清單來自 moda 端點。此為 ommd 實作缺陷，阻塞部署。

**派給誰:** lead (請依 AGENTS.md 派工規則從 main 開 worktree 派 swe-N 修正)

**交接單路徑:** N/A (lead 將依 AGENTS.md 建立 swe-N 工作tree 並寫交接單)

**預計驗證方式:** PM 登錄 defect（Source=defect）後，lead
派 swe-N 從 main 開 `<OMMD-PROVIDER-moda-swe-N>` worktree，修正 ommd 中 model 傳遞邏輯（特別是 crates/oh-my-moda-cli/src/main.rs 及設定讀取），使其不再送出 model=moda，並能以正常模型名稱呼叫 API。修復後在沙盒以已部署 ommd 送出一句話取得回應，並確認請求中不含 model=moda。

## 補充（coordinator 轉達，2026-12-06 20:2x）
**使用者原話：**「參考 opencode 的作法」→ provider／model 設定的設計參考 opencode（屬 AGENTS.md「對標 Claude Code」的例外：moda 平台需要；請 PM 核准並在 REQ 記錄理由）。
opencode 現行文件（https://opencode.ai/docs/providers/ 、/docs/models/ 、/docs/config/）要點：
- 設定 `providers.<id>`：`name`、`env`（金鑰環境變數名清單）、`package`（如 openai-compatible）、`settings.baseURL`、`models`（模型 ID 對應，可用 `modelID` 指定實際送出的名稱、`capabilities`／`limit`）。
- 選模型：`"model": "provider/model"`（provider 到第一個 `/` 為止），CLI `--model provider/model` 只影響單次；`/models` 只改本 session；預設模型不可用時退回可用的最新模型，都不可用報錯。
- 模型清單：一般 OpenAI-compatible／LiteLLM **不自動探索**，需在 `models` 列出；只有 Ollama、LM Studio、vLLM（`/v1/models`）等內建自動探索。→ moda 是否以 `/v1/models` 自動探索，由 SA／PM 依 AGENTS.md 原則（模型清單來自 moda 端點）決定。
- 金鑰：`{env:VAR}`、`{file:path}` 替換；不得寫入設定檔明文。
建議 SA 寫成 REQ：`providers.moda`（baseURL 預設 moda 端點）＋ `model: "moda/<模型>"`，`/model` 列出 moda 端點模型可切換；沿用 `ANTHROPIC_MODEL`／settings.model 作為相容後備。

## 補充 2：Claude Code 現行作法（官方文件 code.claude.com/docs/en/model-config、llm-gateway-connect、settings-reference）
- settings.json **沒有 `provider` 鍵**；provider 由環境變數決定（`ANTHROPIC_BASE_URL`＝gateway；`CLAUDE_CODE_USE_BEDROCK/VERTEX/FOUNDRY=1`）。
- 模型優先序：`/model` > `--model` > `ANTHROPIC_MODEL` > settings `model` > `ANTHROPIC_DEFAULT_MODEL`；`/model` 會寫回 user settings 的 `model`。
- gateway 模型探索：`CLAUDE_CODE_ENABLE_GATEWAY_MODEL_DISCOVERY=1` 時啟動查 `{BASE_URL}/v1/models`，但**只保留 id 含 claude／anthropic 的模型**；其他用 `ANTHROPIC_CUSTOM_MODEL_OPTION`／`modelPicker` 加入。
→ moda 模型（如 NVIDIA-Nemotron-…）會被 Claude Code 的探索過濾掉，這是使用者要參考 opencode（provider/model 分離、列出 moda 所有模型）的理由。現行 ommd 的根本缺陷不論採哪種設計都要修：`ANTHROPIC_MODEL`／settings.model 已設卻送出 `model=moda`，違反上列優先序。

## 補充 3：使用者裁示（2026-12-06 20:3x，取代「補充」段）
**使用者原話：**「用 claude 的作法，取消 opencode 的作法。」
- **作廢**「補充」段的 opencode 設計（`providers.<id>`、`model: "moda/<模型>"`）與「對標 Claude Code 例外」的說法；不新增 `provider` 設定鍵。
- 依「補充 2」Claude Code 作法：provider 由環境變數決定（`ANTHROPIC_BASE_URL` 指向 moda／LiteLLM 端點）；模型優先序 `/model` > `--model` > `ANTHROPIC_MODEL` > settings `model` > `ANTHROPIC_DEFAULT_MODEL`；不得送出 `model=moda`。
- 模型清單：比照 `CLAUDE_CODE_ENABLE_GATEWAY_MODEL_DISCOVERY`／`ANTHROPIC_CUSTOM_MODEL_OPTION`／`modelPicker`；moda 端點非 claude 名稱模型如何出現在 `/model`，由 SA／PM 依「moda 所有模型可選」原則裁決並寫明理由。
- 驗收不變：已部署 ommd 在沙盒以現有環境送出一句話能取得回應、請求不再出現 `model=moda`、`/model` 可切換。

## 補充 4：使用者更正（2026-12-06 20:3x，**最終**，取代「補充 3」）
**使用者原話：**「修正。還是採用 opencode 的作法。因為 claude code 本來就是想綁死自己的 model」
- **「補充 3」作廢**；恢復「補充」段的 opencode 設計：provider 與 model 分離（`providers.moda`：baseURL、金鑰以 `{env:VAR}` 引用、模型清單）、`"model": "moda/<模型>"`、`--model` 單次、`/model` 切換本 session。
- 理由（使用者）：Claude Code 的模型機制綁定自家模型（gateway 探索只留 claude／anthropic 名稱），不適用 moda 多模型平台。屬 AGENTS.md「對標 Claude Code」的例外，已由使用者裁示；SA 在 REQ 記錄此理由與原話，PM 登錄。
- `ANTHROPIC_MODEL`／settings.model 保留為相容後備；任何情況都不得送出 `model=moda`。
- moda 模型清單是否以 `/v1/models` 自動探索：SA／PM 依「moda 所有模型可選」原則決定。
- 驗收：已部署 ommd 在沙盒以現有環境送出一句話能取得回應；`/model` 列出並切換 moda 模型；請求不再出現 `model=moda`。

## 補充 5：使用者裁示環境變數前綴（2026-12-06 20:4x，修正「補充 4」）
**使用者原話：**「需寫明變數要用 OMMD_ or ommd_，不可用 ANTHROPIC_」
- ommd 讀取的所有環境變數（provider 端點、金鑰、模型、設定替換 `{env:VAR}` 的範例與預設）一律用 `OMMD_` 前綴（設定檔鍵名用小寫 `ommd_` 時亦同）；**不得讀取 `ANTHROPIC_*`**。
- **作廢**「補充 4」的「`ANTHROPIC_MODEL`／settings.model 保留為相容後備」；現行啟動時「偵測到舊版環境變數（OMD_*／ANTHROPIC_*），已以後備方式套用」的後備行為一併移除（可改為提示改用 OMMD_* 名稱，但不得採用其值）。
- SA 在 REQ 列出變數名稱對照表（例：`OMMD_BASE_URL`、`OMMD_API_KEY`、`OMMD_MODEL`，實際名稱由 SA 定），附使用者原話。
- 驗收加一條：只設 `ANTHROPIC_*`、未設 `OMMD_*` 時，ommd 不採用 `ANTHROPIC_*` 的值（明確報錯或提示設定 OMMD_*）。
- 部署前 coordinator 需同步改 `scripts/swe-ommd-start.sh` 等啟動 ommd 的腳本改設 OMMD_* 變數：請 lead 在 REQ 定稿後把最終變數名稱寫在本檔 Reply。

## 補充 6：/v1/models 決策權（2026-12-06 20:4x）
**使用者原話：**「關於 /v1/models 也由 sa 參考 opencode 去決策作法」
- 模型清單是否／如何以 `/v1/models` 探索，由 **SA 參考 opencode 作法決定**（opencode：一般 OpenAI-compatible／LiteLLM 需在 `models` 列出；vLLM 等內建 provider 以 `/v1/models` 自動探索、探索到的模型預設關閉 tools；未列入目錄的模型用 `capabilities`／`limit` 補）。取代「補充」「補充 4」中「由 SA／PM 依原則決定」的寫法。
- SA 在 REQ 寫明決定、理由與使用者原話；PM 只登錄排序，不改此決定。

## 補充 7：ommd 直連 moda API，不經 LiteLLM（2026-12-06 20:5x）
**使用者原話：**「ommd 上線後，不再需要 liteLLM 的。那是因為現在 moda 是拿 claude+liteLLM 去接 moda API 的關係。」
- 目標架構：ommd 的 `moda` provider **直接連 moda API**（OpenAI-compatible／moda 原生格式由 SA 依 moda API 實際規格定），不經 `127.0.0.1:4000` LiteLLM。LiteLLM 只是現行 moda CLI（Claude Code＋LiteLLM）的轉接層，不是 ommd 的依賴。
- 「補充」段 LiteLLM 相關說明（cacheFormat 等）僅供參考，不作為需求；`/v1/models` 的作法（補充 6）以 moda API 為對象由 SA 決定。
- 預設端點：SA 在 REQ 寫明 moda API 的預設 base URL（可由 `OMMD_*` 變數覆寫）與認證方式（金鑰由 `OMMD_*` 變數提供）。
- **憑證限制**：不得讀取、引用或要求使用 `~/.config/litellm-moda/master_key`（LiteLLM 用的金鑰）連 moda API；ommd 用的 moda API 金鑰來源由使用者提供，程式碼、測試、log 不得含金鑰。
- 驗收的「已部署 ommd 在沙盒送一句話能取得回應」改為：以 `OMMD_*` 指向 moda API（不經 LiteLLM）取得回應。

## 補充 8：moda API 金鑰與端點（2026-12-06 21:0x，coordinator 事實核對；未讀取金鑰內容）
**使用者原話：**「授權你讓 2 個 key sync。」→ ommd 用的 moda API 金鑰與 LiteLLM 上游用的 moda 金鑰同一來源，不另發、不複製。
- LiteLLM 上游（`~/.config/litellm-moda/config.yaml`，僅看鍵名）：`api_base: https://modaone-llm-api.dginfra.gov.tw/api/v1`，`model: hosted_vllm/<模型>`（OpenAI chat/completions，vLLM 後端），模型：NVIDIA-Nemotron-3-Super-120B-A12B、gpt-oss-120b、Mistral-Large-3-675B-Instruct-2512、gemma-4-31B-it。
- 金鑰唯一來源：`/home/ubuntu/Workspace/.env` 的 `TOKEN=`（systemd 匯出成 `MODA_TOKEN` 給 LiteLLM）。**不是** `~/.config/litellm-moda/master_key`（那是 LiteLLM 自己的 client 金鑰，禁止用於 moda API）。
- 同步方式：ommd 程式只讀 `OMMD_*` 金鑰變數；由啟動腳本（swe-ommd-start.sh、qa 沙盒等，coordinator 維護）在啟動時從 `.env` 的 `TOKEN=` 匯出給該變數，不落地、不印出。ommd 程式本身不得讀 `.env`、`MODA_TOKEN`。
- 給 SA：預設 base URL 可用上列端點；後端是 vLLM，opencode 對 vLLM 以 `/v1/models` 自動探索（補充 6 決策參考）。
- 請 lead 在 Reply 寫下 SA 定案的變數名（端點、金鑰、模型），coordinator 據此改腳本。

## 轉交 triage（coordinator，2026-12-06 20:43）
使用者 2026-12-06 新設 triage（wD:pF8，決策權同 lead）專責擋部署的缺陷：本單改由 triage 依 handoff/TRIAGE-procedure.md 裁決，結果寫在上方 Reply；lead 不再處理。
