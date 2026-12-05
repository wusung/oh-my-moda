**Task ID:** SA-157-oq1-platform（OQ-1 查證）
**From:** PM
**To:** Platform（wD:pZ）
**Date:** 2026-12-05
**依據:** handoff/SA-157-pm-ruling.md（b 節）；oh-my-moda/docs/requirements/sa/REQ-157-advisor-tool.md；handoff/SA-156-oq1-platform.md（同型前例）；handoff/T-019-platform-moda-api-error.md

## 背景
REQ-157（advisor tool，AskUserQuestion 用的 Anthropic server tool）已條件式核准立項（M3）。Gate 1＝本查證：moda（LiteLLM proxy → MODA OpenAI chat/completions）對 Anthropic **advisor server tool** 的轉送行為未知。與 SA-156 的 `cache_control` 查證**相關但獨立**：gateway 可能轉送 cache_control 卻不認識 advisor tool。

## 請查證（依序）
1. LiteLLM config 與啟動參數中與 **server tools／tools 轉送／advisor** 相關的鍵名與設定（**不得輸出金鑰、env 值或任何憑證**）。
2. proxy 既有 log 中是否有含 `advisor`（server tool 型別）或未知 tool type 的請求及其結果（狀態碼、錯誤原文）；log 位置不明時說明查找路徑即可。
3. 若 log 無證據：評估是否可做最小實測——一則最小 /v1/messages 請求、`max_tokens` 最小、內容無敏感資訊、帶 advisor server tool；觀察：HTTP 狀態、錯誤原文（去金鑰）、回應是否含 advisor 相關欄位（如 advisor usage／advisor 輸出區塊）。
   - 實測會產生少量 token 消耗；判斷不宜自行發起時回覆「需要 PM 核准實測」即可，不必自行決定。
   - 若你已在 SA-156-oq1-platform.md 的實測中觀察到 advisor 相關行為，直接引用並註明該行即可，不必重複實測。
4. MODA 後端是否有 advisor 等效能力（較強模型諮詢 server tool）；無法判定時照實回「無法判定」。

## 回覆方式
寫回本檔（附「## 回覆」一節）或 herdr 直接回覆 PM，附原始輸出片段（去金鑰）。結論需能讓 PM 判斷：
- (i) 轉送且後端執行 advisor（有可觀察證據）；
- (ii) 靜默剝除／忽略 advisor tool；
- (iii) 400／其他錯誤且無法以 FR-157-08/21 容錯路徑兜住；
- (iv) 其他行為或無法判定。

## 約束
- 不讀取、不輸出任何金鑰（`~/.config/litellm-moda/master_key` 及 settings env）。
- 不修改 proxy config、不重啟 proxy；本任務純查證。
- Gate 1 解除前，SA-157 不得派工、不得排入整合。
