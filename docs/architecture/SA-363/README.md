# SA-363 OQ-1：moda 端點圖片能力實測（triage，2027-01-01）

**結論：沒有任何模型確認可接受圖片。** 2 類模型明確不支援，4 個因錢包餘額不足未測到，主力模型 `nim/nemotron-3.5-super-120b` 無法判定。

## 方法
- `python3 -I scripts/py/moda_env.py python3 -I docs/architecture/SA-363/probe.py run <model>...`
- 端點：本機 litellm proxy `127.0.0.1:4000`。圖片為腳本產生的 64x64 純紅、純藍 PNG。
- 每模型 5 次：`/v1/messages` 紅、藍、`tool_result` 內藍、chat `image_url` 紅、無圖對照。
- 能力通告：`/v1/models` 無能力欄位；`/model/info` 的 `supports_vision` 8 個模型全是 `null`。
- 原始結果：`result-<model>.json`、`models_*.json`。

## 結果

| 模型 | 帶圖 4 次 | 無圖對照 | 判定 |
|---|---|---|---|
| `nim/nemotron-3.5-super-120b` | 503 `content safety screening is temporarily unavailable` | 200 | **目前不支援**（見「追加測試」） |
| `nim/nemotron-3-ultra-550b` | 400 `multimodal processing is not enabled` | 200 | 不支援 |
| `qwen3.5-9b`、`qwen3.5-2b` | **500** `image input is not supported`（缺 mmproj） | 200 | 不支援 |
| `gemma-4-31B-it`、`Mistral-Large-3-675B-Instruct-2512`、`gpt-oss-120b`、`NVIDIA-Nemotron-3-Super-120B-A12B` | 402 錢包餘額不足 | 402 | **未測** |

## 對 SA-363 設計的影響
1. 閘門維持預設關閉。端點沒有能力欄位，**不實作通告解析**，只做 opt-in。
2. **降級條件不能只看 400／413。** 不支援的模型回 500，主力模型回 503。建議：帶圖請求經既有重試後仍失敗（402 除外），剝圖重送一次並停用本 session 圖片。否則圖片留在歷史裡，之後每次請求都失敗。
3. 目前無法對真實端點驗「看得見」，正向路徑只能用 stub 驗。
4. 尺寸與張數上限（原 P5）未測。

## 追加測試（lead 准許 2 次；`retry-nim_nemotron-3.5-super-120b.json`）
| 時間（UTC） | 請求 | 結果 |
|---|---|---|
| 2026-12-31T17:02:40Z | 帶紅圖 | 503，訊息同前 |
| 2026-12-31T17:02:46Z | 不帶圖 | 200 |

依 lead 判準記為**目前不支援**，不再追加。該模型實際請求共 7 次。

## 未做
- 錢包儲值後再測 4 個 moda 模型（合約成本，屬使用者裁決）。
- moda／LiteLLM 伺服端是否記錄請求本體：未查。
