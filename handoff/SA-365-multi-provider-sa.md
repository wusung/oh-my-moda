**Task ID:** SA-365（多模型來源，新 REQ-323）
**From:** PM
**To:** sa
**Background:** 使用者 2026-12-24 指示產品目標為「對齊 claude code 的功能，提供可以使用 claude code 的介面使用 codex, copilot.... 等 model」。目前 ommd 只有 moda 一個供應商。REQ-221 第二階段（M3～M6）已規劃 Copilot、ChatGPT、GitLab、xAI 的登入，並註明前提是「請求轉接」另立 REQ；本單就是那一份。

**第一步：可行性（先交這一步，PM 裁決後才寫完整條文）**
逐一查 OpenAI、GitHub Copilot、GitLab Duo、xAI，每項附官方文件或條款的網址與查閱日期：
1. 第三方 CLI 可以用哪些認證方式：API key、OAuth、裝置碼。使用訂閱帳號（ChatGPT Plus/Pro、Copilot、SuperGrok）是否為條款允許。
2. OAuth 或裝置碼需要的 client ID 如何取得。**不得使用其他產品的 client ID**；opencode、oh-my-pi 的做法只能參考，不能當成條款允許的依據。
3. 公開而且有文件的 API 有哪些：協定（Chat Completions、Responses、Anthropic Messages）、串流、工具呼叫、圖片、推理內容、用量欄位。沒有公開文件的內部端點標明「不採用」。
4. 條款不明確時標為「不採用，待供應商確認」，不推測。

**第二步：條文（REQ-323）**
- 分批建議：第一批為 OpenAI API key，因為認證方式最明確；其他依第一步的結果排序。
- 轉接層：各供應商一個檔，登記在清單（AGENTS.md 模組化）。列出 ommd 現有功能在各協定上的對應與缺口：工具呼叫、工具名稱長度、system prompt、`tool_result`、圖片、thinking、effort、快取、停止原因、錯誤與重試、token 用量、計價。
- 模型選擇：`--model`、`/model`、`--list-models` 如何指定供應商；同名模型如何分辨。
- 安全：金鑰只送往所屬供應商的端點；專案設定檔不能改變端點或供應商。
- 沒有對應能力時明確告知使用者，不要無聲略過。
- 對 CC 沒有的行為，記錄理由。CC 只支援 Anthropic 模型，本項屬產品目標的擴充。

**限制：** 只查公開文件，不登入任何帳號，不使用真實金鑰，不對供應商端點發送測試請求。需要付費帳號才能驗收的項目列成清單，由 PM 上報使用者。
**順序：** 排在 D-240 的條文之前、進行中的安全條文之後。
**Done when：** 第一步的對照表與分批建議寫在 `## Reply` 之下，標題用 `###`，並列出待 PM 裁決的項目。

## Reply
