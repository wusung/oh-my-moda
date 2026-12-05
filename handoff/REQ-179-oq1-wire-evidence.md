**Task ID:** REQ-179 OQ-1（wire 介面查證）
**From:** Lead（wD:pT）
**To:** PM（wD:pW）
**Date:** 2026-12-05
**依據:** PM 2026-12-05 裁決（REQ-179 backlog 註記；REQ-179 文件 OQ-1 阻塞項）；Lead 指派四路查證（Anthropic 官方文件、LiteLLM 1.111.1 文件/issue、repo 程式碼、本機端點實測）。

## TL;DR（建議裁決）

moda 端點**不支援** Anthropic `output_config.effort`（或任何 `thinking.*` 欄位）——實測靜默丟棄（HTTP 200、無錯誤、無 reasoning 輸出）。moda 上唯一有實證的 effort 通道是 OpenAI 風格 `reasoning_effort`（hosted vLLM 原生欄位，經 LiteLLM 透傳）。**建議**：`wire_effort()` 定為 `reasoning_effort`，僅對 moda/OpenAI-compat 端點送出；`output_config.effort` 僅適用未來直連真 Anthropic 端點。在 moda 平台官方確認前，AC-179-08b 以「mock server 驗 wire 欄位 + 本文件實測紀錄」為據，不宣稱 CC 等價。**官方書面確認仍缺（本文件§5），需 PM 或使用者向 moda 平台取得，或明示以實測證據為驗收依據。**

## 1. moda 端點事實（2026-12-05 實測）

- `http://127.0.0.1:4000` = **LiteLLM 1.111.1**（`/openapi.json` info.version=1.111.1；`/health/liveliness` OK）。`/v1/messages` 為 LiteLLM BETA 翻譯端點（無 request schema，整份 spec 無 output_config／thinking／budget_tokens 欄位定義；`/anthropic/{endpoint}` passthrough 亦無 body schema）。
- 後端為 **hosted vLLM 開源模型**，共 4 個（`/model/info` 實測）：`NVIDIA-Nemotron-3-Super-120B-A12B`、`gpt-oss-120b`、`Mistral-Large-3-675B-Instruct-2512`（`additional_drop_params: ["reasoning_effort"]`）、`gemma-4-31B-it`。**無任何 Anthropic 模型**。
- `litellm_settings.drop_params: true`（SA-156 platform 實測 config，不含金鑰）。

## 2. 實測矩陣（curl，max_tokens=8，2026-12-05）

| # | 路徑 | 欄位 | 模型 | 結果 |
|---|------|------|------|------|
| 1 | POST /v1/messages | `output_config:{"effort":"banana"}` | （nemotron） | HTTP 200，靜默忽略（無 effort 語意） |
| 2 | POST /v1/messages | `thinking:{"type":"enabled","budget_tokens":5}` | nemotron | HTTP 200，靜默接受（未生效） |
| 3 | POST /v1/chat/completions | `reasoning_effort:"high"` | gpt-oss-120b | 200；`reasoning_content` 非空、`completion_tokens_details.reasoning_tokens=5` |
| 4 | 同上 | `reasoning_effort:"banana"` | gpt-oss-120b | **400**，`literal_error`（vLLM 後端 enum 驗證） |
| 5 | 同上 | `reasoning_effort:"low"` | gpt-oss-120b | 200（5.5s） |
| 6 | 同上 | `reasoning_effort:"high"\|"xhigh"\|"max"\|"none"` | gpt-oss-120b | 全部 200 |
| 7 | 同上 | `reasoning_effort:"high"` | Nemotron-3-Super | 200；`reasoning_content` 非空、`reasoning_tokens=8` |
| 8 | 同上 | `reasoning_effort:"xhigh"\|"max"` | Nemotron-3-Super | 200 |
| 9 | 同上 | `reasoning_effort:"banana"` | Nemotron-3-Super | 連兩次逾時（25s／60s，HTTP 000）；疑似後端 hung，非 400。**異常，待模組主複驗** |
| 10 | 同上 | `reasoning_effort:"high"` | Mistral-Large-3 | 200；`reasoning_content` 缺席、usage 無 reasoning token → 被 `additional_drop_params` 靜默丟棄 |
| 11 | POST /v1/messages | `reasoning_effort:"high"` | gpt-oss-120b / Nemotron | 200，且回應內容含 thinking blocks（reasoning 生效） |

補充：SA-156/SA-157（platform 實測）已證實未知欄位（cache_control、advisor tool）在此 gateway **靜默剝除**（200、無 cache tokens、A/B 重放同 id），與本次 `output_config` 行為一致。

## 3. LiteLLM 文件／issue（研究代理查證）

- 非 Anthropic 後端：`reasoning_effort` → 後端原生參數（hosted_vllm 即 OpenAI 形）；`output_config.effort`（含 adaptive thinking）**不會**被轉成 reasoning_effort（BerriAI/litellm issue **#44560**：hosted_vllm 上 0 reasoning tokens）。
- `/v1/messages` 為 BETA；native passthrough（`/anthropic/v1/messages` 或 `supported_endpoints` opt-in）才會原樣轉發；自架 OpenAI-compat 後端即使 opt-in，adaptive thinking / output_config 仍被丟棄（issue **#40890**，open）。
- 1.111.1（2026-11-29）無任何 effort/thinking 修正；另有 #52053（v1.111.x Claude 5 系列 400→strip→200 靜默重試 loop）等已知缺陷。
- Anthropic 官方（對照組）：effort 為 GA、`output_config.effort` 頂層欄位（low/medium/high/xhigh/max）、budget_tokens 對新模型已移除（400）；未知欄位嚴格 400。**這套語意只對真 Anthropic 後端成立。**

## 4. 對 REQ-179 的影響與建議裁決

1. **FR-179-09 wire 欄位 = `reasoning_effort`**（僅 OpenAI-compat/moda 端點送；值映射：low→low、medium→medium、high→high；xhigh/max 對 gpt-oss/Nemotron 實測可送 200，但是否生效未逐一驗證——建議先只實作 low|medium|high，xhigh/max 待 AC-179-08b 驗證後再放行）。
2. **Mistral-Large（及未來 additional_drop_params 含 reasoning_effort 的模型）**：送了也會被靜默丟棄 → SA 需在 FR-179-09 註明 per-model 差異；`/model` 不阻擋，僅行為差異。
3. **`output_config.effort` 不送**（moda 上無意義且會誤導）。若未來接直連 Anthropic 端點，`wire_effort()` 依 endpoint 分派（moda→reasoning_effort；anthropic-direct→output_config.effort）——此分派邏輯不在本 REQ 範圍時，至少留隔離點與 TODO。
4. **AC-179-08b 驗收方式**：mock server（WireMock）斷言請求 body 含 `reasoning_effort` 且值正確；vcr/錄製 moda 實測可作附錄證據。**不以**「打真 moda 端點」為 CI 驗收（非 hermetic）。
5. **NFR**：reasoning_effort 生效與否對使用者可見（thinking 區塊出現），符合「不靜默丟棄」的 spirit——但 Mistral 會靜默丟，須文件明示（或 warn log：已知模型清單命中時 `--debug` 印一行）。

## 5. 缺口與需 PM／使用者決策

- **無 moda 平台官方文件或書面確認**；以上皆實測與第三方 issue。若 PM 要求「平台確認」，需請使用者（或平台團隊）提供：① `reasoning_effort` 是否為 moda 對外承諾欄位；② 各模型支援矩陣（enum 值、xhigh/max）；③ Mistral drop 行為是否預期。
- 記憶體中的 Nemotron `reasoning_effort=banana` 連續 timeout（HTTP 000）與 gpt-oss 400 行為不一致；Nemotron 的 enum 驗證與逾時語意未定案，不建議把 Nemotron 列為驗收模型。
- 本報告未修改任何程式碼、未讀取 master_key／settings 金鑰；實測僅用既有 `ANTHROPIC_AUTH_TOKEN` 環境變數（未印出）。

**請 PM 裁決**：(a) 接受上述 wire 裁決（reasoning_effort、mock-server AC-179-08b、Mistral 註記）作為 AC-179-08b 依據；或 (b) 退回並要求先取得 moda 平台書面確認；或 (c) 其他。
