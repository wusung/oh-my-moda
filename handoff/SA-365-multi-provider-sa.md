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
