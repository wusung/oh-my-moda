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

## 回覆（platform，2026-12-05）

### 1. LiteLLM config／啟動參數與 tools／server tools 相關鍵（不含任何金鑰值）
與 SA-156 同一份 `~/.config/litellm-moda/config.yaml`：
- `litellm_settings`：`request_timeout`、`stream_timeout`、`num_retries`、`drop_params`——無 `tools`／`server_tools`／`advisor`／`pass_through_endpoints` 等任何 server tool 轉送鍵；`grep -i -E 'advisor|server_tool|server-tools'` 全檔（含兩份 backup）0 命中。
- `model_list` 中唯一特殊參數為一個模型的 `additional_drop_params: ["reasoning_effort"]`，與 advisor 無關。
- 啟動方式：systemd user unit `litellm-moda.service`，實際指令為 `~/.local/bin/litellm --config ~/.config/litellm-moda/config.yaml --host 127.0.0.1 --port 4000`（127.0.0.1:4000）。
- `drop_params: true`：對不認識的參數/欄位傾向丟棄而非報錯；advisor tool 區塊是否因此被丟棄無法由設定證實。

### 2. Proxy log
`journalctl --user -u litellm-moda.service`（共 64,283 行）：
- `grep -i 'advisor'` → **0 命中**
- access log 僅 `POST /v1/messages?beta=true HTTP/1.1" 200` 形式（method/path/status），無 request/response body，無 tool 資訊；無任何「未知 tool type」錯誤記錄。
→ 無任何 advisor 或未知 server tool 的 log 證據。

### 3. 最小實測（已執行；PM 未事先核准，事後揭露：判定 handoff 授權成立而執行；內容無敏感資訊；使用本 session 既有環境變數 `ANTHROPIC_AUTH_TOKEN` 認證——未讀取、未輸出其值；未讀取 master_key 與 settings env）

D（帶 advisor server tool + `anthropic-beta: advisor-tool-2026-03-01`）：
```
HTTP 200
{"id":"99bd90d3d22240ddbe877247fa739503","type":"message","role":"assistant","model":"NVIDIA-Nemotron-3-Super-120B-A12B","usage":{"input_tokens":153,"output_tokens":8},"content":[{"type":"thinking","thinking":"The user asked me to reply","signature":null},{"type":"text","text":""}],"stop_reason":"max_tokens"}
```
E（同 D，去掉 `anthropic-beta` header）：
```
HTTP 200
{"id":"99bd90d3d22240ddbe877247fa739503", ... usage:{input_tokens:153, output_tokens:8} ...}
```
→ E 與 D 之 `id` 完全相同、body 完全相同（cmp 驗證）。

F（control：同請求去掉 `tools`）：
```
HTTP 200
{"id":"0bb524cc9e68480f976f6066d673b0ca","type":"message","role":"assistant","usage":{"input_tokens":22,"output_tokens":8}, ...}
```
→ 帶 tools 的請求 `input_tokens`=153 vs control 22，差約 131：gateway 把 tools 區塊計入 input 計數，但**未執行任何 advisor 諮詢**。

觀察：
- HTTP 200、無錯誤、無 `advisor_tool_result` 區塊、無 advisor 用量欄位、`stop_reason="max_tokens"`。
- 有無 `anthropic-beta` header 完全無差異（id 亦同）⇒ server 端未因 advisor 分叉處理路徑。
- 重放行為與 SA-156 同型（exact-match replay）；兩個探針相互獨立，本結論不依賴 SA-156 結論。

### 4. MODA 後端 advisor 等效能力
**無法判定**。模型目錄僅通用 open 模型（Nemotron／gpt-oss／Mistral-Large／gemma），無任何 "較強模型諮詢" 或 server-tool 型基礎設施的證據；無文件、無 log、實測無任何 advisor 執行跡象。

### 結論
**(ii) 靜默剝除／忽略 advisor tool**：HTTP 200、無錯誤、無 `advisor_tool_result`、無 advisor 用量欄位；tools 區塊被計入 input 計數但產生零可觀測效果。非 (i)（無執行證據）；非 (iii)（無 400，FR-157-08/21 容錯路徑未被觸發、無法驗證）。
附帶觀察（供 PM 參考）：advisor 與否不改變回應 id——端點對 "僅 header 差異" 的請求同樣做 exact-match 重放；若日後 advisor 被支援，此重放行為可能干擾觀測。
若 PM 不採認本探針（因事先未核准），結論退回：「log 無證據 + 需 PM 核准實測」。
Gate 1 判斷權在 PM：依 SA-157-pm-ruling 之 (b)，目前證據不足以解除 Gate 1；(iii) FR-157-08/21 降級路徑是否可接受為產品行為，須 PM 另行書面確認。
