**Task ID:** SA-183（OQ-2 前置探測）
**From:** Lead
**To:** platform（wD:pZ）— **BATCH-20261205-2123 完成後才執行**
**Date:** 2026-12-05
**前置:** BATCH-20261205-2123（D-016＋SA-174）已結束（PASS 或 FAIL 皆可）才開始；探測不得在批次進行中執行。
**性質:** 唯讀探測，不改任何程式碼／設定。以 SA-157 先例辦理。不得印出任何金鑰或 token。

## 目的

確認 moda 平台（`ANTHROPIC_BASE_URL`，如 <http://127.0.0.1:4000>）對以下三項的真實行為，供 REQ-183（MCP tool search）OQ-2 裁決：
1. `defer_loading`（tools 陣列中 tool 定義的欄位）是否被轉發？
2. 回應中的 `tool_reference` 區塊是否原樣返回？
3. `anthropic-beta` 標頭（tool-search beta）是否被接受；**未知 beta 值**會被拒絕（400/422）還是靜默忽略？

## 步驟

1. 確認 BATCH-20261205-2123 已結束（`ls /home/ubuntu/Workspace/oh-my-moda/docs/batches/20261205-2123.md` 存在＝已結束）。未結束就先等待，不要開始。
2. 查 Anthropic 官方文件取得 tool-search 正確的 beta 字串；**不得自行編造**。若無法查證，回報「無法取得 beta 字串」並停止。
3. 以 ommd／既有 moda 設定對 moda 端點送最小 `/v1/messages`：
   - `tools`：一個 dummy tool（如 `{"name":"dummy_probe_tool","description":"probe","input_schema":{"type":"object","properties":{}}, "defer_loading": true}`）；
   - 帶查證後的 tool-search beta 標頭；
   - `messages`：單則 `ping`；`max_tokens` 取最小可用值。
4. 再送一組**對照請求**：同上但 beta 標頭填入明顯無效值（如 `anthropic-beta: tool-search-probe-invalid-000`）。
5. 記錄兩組請求各自的：HTTP status、回應 body 前 40 行（遮蔽金鑰／token 樣式）、`tool_reference` 是否出現、dummy tool 的 `defer_loading` 是否被回顯或剝除。
6. 寫入本檔（覆寫本檔，改為 `SA-183-oq2-probe-結果` 格式）或另存 `handoff/SA-183-oq2-probe-result.md`（擇一，擇其一即可）：記錄上述事實、使用的 beta 字串、對照組行為、對 REQ-183 可行性的結論（(i) 轉發/接受 (ii) 靜默剝除 (iii) 明確拒絕 4xx (iv) 無法確認）。
7. 通知 PM（wD:pW）與 lead（wD:pT）：一行，附結果檔路徑。

## 限制

- 唯讀；不修改程式碼／設定／帳號；不建立檔案於 repo 外的臨時以外位置。
- 不讀取、不輸出 `~/.config/litellm-moda/master_key` 與 `~/.config/claude-oauth/*` 的**內容**（可經既有環境機制使用，但不得 echo／列印）。
- 不得在 probe 之外送出其他請求；總請求數 ≤ 3。
- 不修改 REQ-183 或任何 backlog；結論由 PM 裁決去留。
- 若環境無法連線或 moda 無回應：記錄「無法確認」並停止，不重試超過 2 次。

## 背景

- REQ-183-tool-search.md §OQ-2：moda 未書面確認前，FR-183-02(d) 探測機制是唯一保證不壞的路徑；若 moda 不支援，REQ-183 實質無價值，PM 將考慮改列 Deferred。
- 完整裁決脈絡見 `handoff/SA-183-ruling-lead.md`。
