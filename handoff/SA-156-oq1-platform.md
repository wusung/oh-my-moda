**Task ID:** SA-156-oq1-platform（OQ-1 查證）
**From:** PM
**To:** Platform（wD:pZ）
**Date:** 2026-12-05
**依據:** handoff/SA-156-pm-ruling.md（b 節）；oh-my-moda/docs/requirements/sa/REQ-156-prompt-caching.md；handoff/T-019-platform-moda-api-error.md（LiteLLM proxy 架構事實）

## 背景
REQ-156（prompt caching）已條件式核准立項，Gate 1＝本查證。現有事實：moda 端點＝LiteLLM proxy（127.0.0.1:4000）將 Anthropic `/v1/messages` 轉為 MODA OpenAI chat/completions；MODA 無 `/v1/messages` 原生端點；repo 無任何 `cache_control` 實測紀錄。

## 請查證（依序）
1. LiteLLM config（例：`~/.config/litellm-moda/config.yaml`）中與 caching 相關的鍵名與布林值（**不得輸出金鑰、env 值或任何憑證**）。
2. Proxy 既有 log 中是否出現含 `cache_control` 的請求及其結果（狀態碼、cache 用量欄位有無）；若 log 位置不明，說明查找路徑即可。
3. 若 log 無證據：評估是否可做最小實測——兩次相同 system＋同一 `cache_control` 標記、`max_tokens` 取最小值、內容無敏感資訊。若做，回報：是否 HTTP 400（錯誤原文，去金鑰）；usage 是否含 `cache_creation_input_tokens`／`cache_read_input_tokens` 或 OpenAI 等價物（如 `prompt_tokens_details.cached_tokens`）；第二次請求是否命中。
   - 實測會產生極少量 token 消耗；若你判斷不宜自行發起，回覆「需要 PM 核准實測」即可，不必自行決定。
4. MODA 後端是否有伺服器端 prompt cache 能力；無法判定時照實回「無法判定」，不得推測。

## 回覆方式
寫入 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-156-oq1-platform.md`（或 herdr 直接回覆 PM），附原始輸出片段（去金鑰）。結論需能讓 PM 判斷三選一：
- (i) 轉送且後端快取生效（含可見的 cache 用量欄位）；
- (ii) 靜默剝除（回應成功但無 cache 欄位／恆 0）；
- (iii) 400 拒絕且 FR-156-10（marker 移至最後 user message 重送）無法生效；
或第四種：其他行為／無法判定。

## 約束
- 不讀取、不輸出任何金鑰（`~/.config/litellm-moda/master_key` 及 settings env）。
- 不修改 proxy config、不重啟 proxy；本任務純查證。
- 本查證結論出爐前，SA-156 不得派工（PM 閘門）。
