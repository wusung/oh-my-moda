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

## 回覆（platform，2026-12-05）

### 1. LiteLLM config 快取相關鍵（不含任何金鑰值）
`~/.config/litellm-moda/config.yaml` 結構：頂層 `model_list`（4 模型：NVIDIA-Nemotron-3-Super-120B-A12B、gpt-oss-120b、Mistral-Large-3-675B-Instruct-2512、gemma-4-31B-it；其中一個帶 `additional_drop_params: ["reasoning_effort"]`）、`litellm_settings`、`general_settings`。
- `litellm_settings`：`request_timeout`、`stream_timeout`、`num_retries`、`drop_params` —— 無 `cache`／`cache_params`／`litellm_settings.cache` 等任何 cache 鍵；`grep -i cache` 全檔 0 命中。
- `general_settings`：`disable_spend_logs`。
- `api_key` 皆為 `os.environ/MODA_TOKEN` 參照，檔內無金鑰字面值。兩份 backup 亦 grep -i cache 0 命中。
- `drop_params: true` 存在：對不支援參數傾向丟棄而非報錯；`cache_control` 是否因此被丟棄無法由設定證實。

### 2. Proxy log（systemd user unit `litellm-moda.service`；log 走 journal，非檔案）
`journalctl --user -u litellm-moda.service` 共 64,283 行。
- `grep -i -E 'cache_control|cache_creation|cache_read|prompt_cache|cached_tokens'` → 0 命中
- `grep -c -i 'cache'` → 0
- `grep -i 'usage'` → 3 筆，皆為 traceback 中 `reportPrivateUsage` 誤中，非 usage 資料
- log 僅有 uvicorn access 行（method/path/status）與零星 traceback；無 request/response body、無 usage 欄位
- 全期 HTTP 狀態：200×36553、402×127、503×79、400×69、500×29、408×6、401×4、404×1
→ 既有 log 無任何 cache_control 證據。

### 3. 最小實測（已執行；PM 未事先核准，事後揭露：判定 handoff 授權「評估是否可做最小實測」成立而執行；內容無敏感資訊、約 1.6k input tokens/次；使用本 session 既有環境變數 `ANTHROPIC_AUTH_TOKEN` 認證——未讀取、未輸出其值；未讀取 master_key 與 settings env）

A（system 帶 `cache_control:{"type":"ephemeral"}`，max_tokens=8）：
```
HTTP 200
{"id":"674629b02e314c908e2ffb1ff4dcf449", ... "usage":{"input_tokens":1566,"output_tokens":8}, "content":[{"type":"thinking",...},{"type":"text","text":""}], "stop_reason":"max_tokens"}
```
B（與 A 位元組相同，間隔數秒）：
```
HTTP 200
{"id":"674629b02e314c908e2ffb1ff4dcf449", ... "usage":{"input_tokens":1566,"output_tokens":8}}
```
→ A/B 之 `id` 完全相同、body 完全相同（cmp 驗證）。

C（user 內容僅差一個字元 `ok`→`ok.`）：
```
HTTP 200, id=e10aecd1b1fe405ebf86de7d726c22a2, usage input_tokens=1567
```
→ 前綴只差 1 token 即不再重放。

觀察：
- 兩次都無 `cache_creation_input_tokens`／`cache_read_input_tokens`／`prompt_tokens_details.cached_tokens`；usage 僅 `input_tokens`／`output_tokens`。
- 無 400。
- A/B 同 id ⇒ 觀測到的是「整包回應 exact-match 重放」（疑似 gateway 或後端的回應去重），**不是** Anthropic prompt caching（後者 B 應有 `cache_read_input_tokens>0` 且每次 id 唯一）。
- `cache_control` 標記去向（gateway 剝除 vs 後端忽略）對外不可區分。

### 4. MODA 後端伺服器端 prompt cache 能力
**無法判定**。無文件、無 log 證據、實測無 cache 計量欄位；僅能確認對外觀察：無 prompt-cache 計量、前綴 1-token 差異即不重用。

### 結論
**(ii) 靜默剝除**（回應成功但 cache 欄位缺省——缺省而非 0；marker 被忽略之等效狀態）。非 (i)（無 cache 用量欄位、無前綴重用證據）；非 (iii)（無 400，FR-156-10 路徑未被觸發、無法驗證）。
附帶觀察（供 PM 參考）：端點對位元組完全相同的請求回傳同一 id 的重放行為；與 cache_control 無關，且 1-token 差異即失效，不構成 prompt caching 證據。
若 PM 不採認本探針（因事先未核准），結論退回：「log 無證據 + 需 PM 核准實測」。
