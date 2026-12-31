# REQ-403：子代理因 API 錯誤中止時的回報（SA-427）

## 功能描述

子代理因 API 錯誤中止時，主代理要知道「中止了」、原因，以及已經做出的部分結果。

## 現況（ommd 部署版實測，2026-12-31）

前景子代理遇 529、429、400，不論先前有沒有產生文字，`Agent` 工具一律回錯誤，內容是原始端點錯誤 JSON（`model endpoint 127.0.0.1 returned HTTP 529: {...}`）；已產生的文字遺失。輸出：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/g13/out/om-bin.txt`。

## Claude Code 行為（2.1.358）

來源：https://code.claude.com/docs/en/sub-agents （API errors in subagents）、https://code.claude.com/docs/en/errors ；實測 `sa-tmp/g13/out/cc-bin.txt`。前景：

| 情形 | `tool_result` |
|---|---|
| 429、529，先前沒有文字（或只有工具呼叫） | `is_error`：`Agent terminated early due to an API error: <錯誤文字> (error type <類型>, HTTP <狀態>, model sent to the API: <模型>)`〔文、實〕 |
| 429、529，先前已有文字 | **成功**：第一段為同樣的 `Agent terminated early …` 訊息，接 `Everything below is PARTIAL output recovered from the agent before it was cut off. The agent did NOT finish its task — treat these results as incomplete.`、用過的工具清單與部分輸出〔文、實〕 |
| 400（非限流、過載、伺服器錯誤） | 即使已有文字仍為 `is_error`，訊息同第一列，附可用 `SendMessage` 接續的提示〔實〕 |

背景：子代理標為失敗，結束時主代理收到指出 API 錯誤並附最後輸出的訊息〔文；未實測〕。

## 使用者故事

作為派子代理做長工作的使用者，服務過載時我要保留它已經寫出的結果，而且主代理不能把半成品當成完成。

## 功能需求

- FR-403-01：子代理的回合因 API 錯誤結束（重試與 fallback model 用盡後），回報訊息以 `Agent terminated early due to an API error: ` 開頭，接可讀的錯誤文字與 `(error type <類型>, HTTP <狀態>, model sent to the API: <模型>)`。類型沿用 REQ-309 FR-309-23 的對應。不貼原始回應 JSON；端點回的 `error.message` 保留。
- FR-403-02：錯誤屬限流、過載或伺服器錯誤，且子代理已產生過文字 → 回成功結果：FR-403-01 的訊息、PARTIAL 註記（文字同上表）、用過的工具名稱清單、已產生的文字。
- FR-403-03：其他情形回錯誤結果。子代理可接續時（REQ-148／`SendMessage`），附接續方式與代理代號。
- FR-403-04：背景子代理標為失敗；完成通知含 API 錯誤與最後輸出。
- FR-403-05：部分輸出與一般子代理回報走同一套長度上限與安全處理。
- FR-403-06：會話紀錄與 `SubagentStop` 以實際結束原因記錄，不得記成正常完成。

## 非功能需求

- NFR-403-01：錯誤訊息不得含金鑰、標頭或帶帳密的 URL。

## 驗收條件

`-p`、stub；子代理的第一個回應含文字 `MARK-PARTIAL` 與一個 `Read` 呼叫，第二個請求回錯誤。

- AC-403-01：529、429 各一次 → 主代理收到的 `tool_result` 非 `is_error`，含 `Agent terminated early`、`PARTIAL`、`MARK-PARTIAL`。
- AC-403-02（對照）：子代理第一個請求就回 529 → `is_error`，含 `Agent terminated early`、`error type server_error`、`HTTP 529`，不含 `PARTIAL`。
- AC-403-03（對照）：部分輸出後回 400 → `is_error`，不含 `MARK-PARTIAL`。
- AC-403-04：背景子代理重做 AC-403-01 → 完成通知為失敗，含錯誤與 `MARK-PARTIAL`。
- AC-403-05：任一情形的 `tool_result` 不含 `"type": "error"` 的原始 JSON。

## 相依

REQ-191（背景通知）、REQ-309 FR-309-23。

## 開放問題

- fallback model 切換成功時 CC 在回報首行註明 `⚠ This agent switched to <model> …`〔文〕；ommd 子代理目前是否套用 fallback chain 未查，不列入本 REQ。

**PM 裁決（2026-12-31，SA-427 派工）：**
1. AC-403-04（FR-403-04）移到 SA-428，本單驗 AC-403-01、02、03、05。
2. 串流中途出錯遺失部分輸出另立 D-367。
3. FR-403-01 的「以…開頭」指 `tool_result` 的內容欄位值。
4. `SendMessage` 目前只排佇列，本單不附接續提示。
5. 出錯時不觸發 `SubagentStop`（CC 未實測）；`StopFailure` 歸 SA-413。

## 變更紀錄

- 2026-12-31：初版（SA-427；CC 2.1.358 與 ommd 部署版前景實測）。
