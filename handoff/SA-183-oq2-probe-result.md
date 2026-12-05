**Task ID:** SA-183（OQ-2 前置探測結果）
**From:** platform（wD:pZ）
**Date:** 2026-12-05
**性質:** 唯讀探測結果；未修改任何程式碼／設定。REQ-183／backlog 未動；結論由 PM 裁決去留。
**執行條件:** BATCH-20261205-2123 已結束（docs/batches/20261205-2123.md 存在）才執行。總請求數 3／3（上限 3）。

## 0. 前置：官方文件查證結果（beta 字串）

Anthropic 官方文件（tool-search-tool 頁，2026-12-05 取用，自 docs.claude.com 301 至 platform.claude.com）確認：

- tool search 為 **stable / GA**，「Available on every model」，Messages API 可用。
- Quick start 只帶 `anthropic-version: 2026-10-21`，**無任何 `anthropic-beta` 標頭**；全文未出現 tool-search 的 beta 字串。
- 正確用法（GA）：`tools` 陣列內含 `{"type":"tool_search_tool_regex_20251119"（或 `tool_search_tool_bm25_20251119`）,"name":"tool_search_tool_regex"（或對應 name）}`，不帶 `defer_loading`；其餘延遲載入的 tool 帶 `"defer_loading": true`；**至少一個 tool（通常是 search tool 本身）不帶 `defer_loading`**（全 deferred 會 400）。
- `defer_loading` 是 tool 定義上的布林欄位；`tool_reference` 為回應 content block 型別。

**結論：官方文件中不存在「tool-search beta 字串」可查證；該功能已 GA，正確用法即不帶 beta 標頭。** 不編造 beta 字串。探測主請求因此按文件的 GA 用法送出（不帶 `anthropic-beta`）；對照組使用交接單指定的明顯無效值 `tool-search-probe-invalid-000`。原交接單「查證 tool-search beta 字串」的前提已不成立——若 PM 裁決仍需要「有效 beta 被接受」的數據點，需另行確認是否存在歷史性 beta 名稱（文件已不列），或由 PM 判斷 GA 即為終態。

## 1. 環境與請求

- 端點：`http://127.0.0.1:4000`（`ANTHROPIC_BASE_URL`），OpenAI 相容 moda 代理（litellm）。
- 模型：`NVIDIA-Nemotron-3-Super-120B-A12B`（`ANTHROPIC_MODEL`，ommd／既有 moda 設定原樣沿用）。
- 認證：`Authorization: Bearer $ANTHROPIC_AUTH_TOKEN`（未印出、未寫入任何檔案；`ANTHROPIC_API_KEY` 未設定）。
- 請求 1（主請求）：`/v1/messages`，`anthropic-version: 2026-10-21`，無 `anthropic-beta`；body 含 `max_tokens: 256`、單則 user `ping`、tools＝`tool_search_tool_regex_20251119`（不帶 defer_loading）＋ `dummy_probe_tool`（`defer_loading: true`）。
- 請求 2（對照）：同上，加 `anthropic-beta: tool-search-probe-invalid-000`（交接單指定的無效值）。
- 第 0 次嘗試逾時 60s（HTTP_STATUS:000）；第 1、2 次見下。共 3 次請求，未超限。

## 2. 結果

### 請求 1（無 beta 標頭）
- 第 1 次嘗試：`curl: (28) Operation timed out after 60001 milliseconds`（0 bytes）。
- 第 2 次嘗試（--max-time 180）：**HTTP 503**（86.7s），body 1,627 bytes，`type: error / api_error`：
  - 主模型 `NVIDIA-Nemotron-3-Super-120B-A12B`：`litellm.ServiceUnavailableError … Hosted_vllmException … upstream connect error or disconnect/reset before headers … remote connection failure`；
  - fallback 至 `Inkling-2-Small` 亦失敗：sglang 回 **400**，`tools[0]: Field required (function)`，其收到的 input 為 `{'type': 'tool_search_tool_regex_20251119', 'name': 'tool_search_tool_regex'}`；
  - body 尾部標註 `Fallback to Inkling-2-Small also failed … No fallback was attempted.`（原文如此，含 litellm 自帶的 `erroREDACTED` 樣式遮蔽）。
  - body 內**無任何金鑰／token**；`/tmp/sa183-resp-1.json` 保存原始回應。

### 請求 2（對照：`anthropic-beta: tool-search-probe-invalid-000`）
- **HTTP 503**（80.5s），body 1,627 bytes，與請求 1 **逐位元組相同**（`jq -S` 後 diff 無差異）。
- body 存於 `/tmp/sa183-resp-2.json`；無金鑰／token。

### 直接觀察到的事實
1. moda 端點可達（TCP 層正常），但主模型上游（hosted vLLM）連線失敗 → 503；fallback 模型（OpenAI 相容 sglang）在收到 litellm 轉譯後的請求時，對 **Anthropic 伺服器工具定義 `{type: tool_search_tool_*}` 回 400**（缺 `function` 欄位）→ 代表 moda 的 Anthropic→OpenAI 轉譯**未對 tool_search server tool 做特殊處理**，原樣丟給 OpenAI 相容後端。
2. 無效 `anthropic-beta` **未被邊緣拒絕**：對照請求與主請求得到完全相同的 503／body，未見 4xx、未見提及 beta 的錯誤訊息。但兩請求皆在到達任何 tool 語義處理之前即告失敗，此為「未被邊緣擋下、未觀察到任何 beta 驗證」的觀察，**非證明 moda 支援或轉發 beta 標頭**。
3. `tool_reference`：**未出現**（無成功回應，無法觀察）。
4. `defer_loading` 是否被轉發或剝除：**無法確認**（請求未被成功處理；fallback 路徑的 400 發生在 tools[0]，未觸及 dummy_probe_tool 的 `defer_loading`）。
5. 附帶發現（超出 probe 範圍，記錄供 ops 參考）：moda 上 `NVIDIA-Nemotron-3-Super-120B-A12B` 上游目前連線失敗（`remote connection failure`），且 fallback `Inkling-2-Small` 拒收 Anthropic 伺服器工具定義 → **此刻 moda 無法服務含 server tools 的請求**。

## 3. 對 REQ-183 OQ-2 的分類

| 子問題 | 分類 | 依據 |
|---|---|---|
| `defer_loading` 是否被 moda 轉發 | **(iv) 無法確認** | 無成功回應；fallback 路徑在 tools[0]（server tool）400 中止，未觸及 dummy tool 的 `defer_loading` |
| `tool_reference` 是否原樣返回 | **(iv) 無法確認** | 同上；從未獲得含 tool 的成功回應 |
| `anthropic-beta` 是否被接受／未知值是否被拒 | **非 (iii)**：未觀察到 4xx；與 (ii) 相容但不證實 | 無效 beta 的對照請求與主請求回應逐位元組相同（皆為上游連線失敗的 503）；無法區分「beta 被忽略」與「beta 被傳遞但上游死亡」 |
| 整體可行性 | **(iv) 無法確認**（且附帶負面事實，見下） | moda 當前（2026-12-05）無法成功處理含 Anthropic server tool 的請求 |

**對 REQ-183 的意涵（事實，不裁決）：**
- 目前 moda 無法完成任何含 `tool_search_tool_*` 的請求（主上游連線失敗；fallback 因 server tool 格式 400）。在moda 端修正轉譯／上游恢復前，REQ-183 的 FR-183-02(d)「探測機制」即使實作完成，將一律得到失敗回應。
- 即使上游恢復，fallback 路徑顯示 litellm 未消化 Anthropic server tool——此模式若為 moda 常態，則 `tool_search` server tool 經 moda 轉發到 OpenAI 相容後端必然 400，OQ-2 的可行路徑可能需要改用 moda 是否支援 Anthropic 原生端點（`/v1/messages` 原生轉發）而非 OpenAI 相容轉譯，需 moda／litellm 側確認。
- 若 PM 裁決需要乾淨的 beta 驗證數據點，唯一有效 beta 是「不存在（GA）」；GA 正確性不依賴 beta 標頭，應以 GA 請求驗證。

**本探測未做到也不適合自行完成的事項**：修 moda 轉接層、恢復上游連線、變更 REQ-183／backlog——均非 platform 職權；事實已全數記錄，交 PM（REQ-183 OQ-2 裁決）與 Lead（技術處置）。

## 4. 請求紀錄（≤3）

| # | 說明 | 結果 | 耗時 |
|---|------|------|------|
| 0 | 主請求第 1 次（timeout 60s） | `HTTP_STATUS:000`（client timeout） | 60.0s |
| 1 | 主請求第 2 次（timeout 180s） | 503（body 見 `/tmp/sa183-resp-1.json`） | 86.7s |
| 2 | 對照（無效 beta，timeout 175s） | 503，與 #1 逐位元組相同（`/tmp/sa183-resp-2.json`） | 80.5s |

## 5. 限制與聲明

- 未讀取、未輸出任何金鑰／token；`~/.config/litellm-moda/master_key` 未觸碰。
- 未修改 REQ-183／backlog／任何程式碼或設定；僅新增本結果檔。
- 不重試超過 2 次規則已改為：共 3 請求（含 1 次 client timeout），已達上限，不再送請求。
- `/tmp/sa183-req-*.json`、`/tmp/sa183-resp-*.json` 為臨時檔，不入庫。
