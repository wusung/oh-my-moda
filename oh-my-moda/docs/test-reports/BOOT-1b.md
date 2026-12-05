# 測試報告：BOOT-1b ommd 模型可選（--model / --list-models / /model）

## 測試環境
- 分支：`BOOT-1b-swe-1056`
- Worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/BOOT-1b-swe-1056`
- 基底：`6b380ba` 開工；期間 develop 前進至 `401fe77`（`INTEGRATE-fix-6b380ba`：name_validation mock 化＋報告），本分支 rebase 至 `401fe77` 後複驗
- 日期：2026-12-05

## 實作摘要
- `AnthropicModel::list_models()`（`crates/oh-my-moda-model/src/anthropic.rs`）：`GET {endpoint}/v1/models`（base 以 `/v1` 結尾時用 `{base}/models`），與聊天端點同一 base 與認證（`x-api-key` + `anthropic-version`）；解析 OpenAI 格式 `{"data":[{"id":...}]}`；非 2xx、JSON 解析失敗、缺 `data` 陣列一律回 `Err`，訊息只含 host（無 token）。models URL helper `models_url()`。
- CLI 參數（`main.rs`）：`--model <NAME>`（本次呼叫覆寫模型，優先級高於 settings `model.name` / `ANTHROPIC_MODEL` / claude settings env / 預設 `moda`）、`--list-models`（fetch 後逐行印 model id，exit 0；失敗印 `ommd: <原因（含 host）>`，exit 1）。
- `--model` 顯式指定時於 `async_main` 入口統一驗證：`/v1/models` 取不到 → exit 1（訊息含原因）；清單不含該名稱 → exit 1，stderr 列出可用模型清單；驗證通過才會進入 `--print` / interactive / 其他路徑。
- Interactive `/model`（於 `interactive_loop`，優先於 slash handler）：`/model` 列出端點模型並以 `* ` 標示目前模型；`/model <name>` 驗證通過後切換該 session 後續非 slash 請求使用的模型；失敗時錯誤訊息含完整可用清單、不切換。`/model` 取清單失敗 → 印 `ommd: <原因>`，不切換。
- 未指定時 fallback 鏈與 BOOT-1 完全一致（預設 `moda`）。

## 自動化測試結果
- `cargo test --workspace --no-fail-fast`（一般環境）：**220 passed / 0 failed**（develop `401fe77` 基底 + 本次新增 7）。
- 乾淨環境（`env -u ANTHROPIC_AUTH_TOKEN -u ANTHROPIC_API_KEY -u ANTHROPIC_BASE_URL -u MODA_API_KEY -u ANTHROPIC_MODEL`）：**220 passed / 0 failed**（rebase 後最終樹複驗；開發中途版本亦為 220/0）。
- 新增 `crates/oh-my-moda-cli/tests/boot1b_model.rs`（7 個測試，全部走 TcpListener mock，零真實網路）：

| 測試 | 對應 AC | 內容 |
|------|---------|------|
| `list_models_prints_endpoint_models` | AC1 | `--list-models` 逐行印出 mock 端點 `moda`/`alpha-model`/`beta-model`，exit 0 |
| `print_with_each_listed_model_succeeds` | AC2/AC3 | `--print --model alpha-model`、`--model beta-model` 皆 exit 0、stdout 含 `2`；且捕獲的 `/v1/messages` body `model` 欄位等於指定模型 |
| `print_with_unknown_model_fails_with_available_list` | AC4 | 未知模型 → exit≠0、stderr 含被拒名稱與三個可用模型名、無 panic、且**不發出** `/v1/messages` |
| `list_models_unreachable_endpoint_exits_nonzero` | AC4 同型（取清單失敗） | 端點不可達 → `--list-models` exit≠0、stderr 含 `ommd:` 與 host |
| `model_flag_unreachable_endpoint_exits_nonzero` | AC4 同型（驗證取清單失敗） | 端點不可達 → `--model x --print` exit≠0、stderr 含 `ommd:` 與 host |
| `interactive_model_list_switch_and_use` | AC5 | stdin 餵 `/model`、`/model no-such-model`、`/model beta-model`、`1+1=?`、`/exit`：stdout 含清單且 `* moda` 標示當前、stderr 含可用清單（拒絕未知模型、不切換）、`Model switched to beta-model`、答案 `2`；捕獲的 `/v1/messages` body `model == "beta-model"` |
| `interactive_model_fetch_failure_keeps_current_model` | AC5 失敗路徑 | `/v1/models` 回 500 時 `/model` 印 `ommd:` 錯誤、不切換；後續提問仍以 `moda` 送出 |

## 既有測試修正（揭露）
- `tests/name_validation.rs`（`name_128_chars_accepted`）會走 `--print` → 模型呼叫；乾淨環境因無憑證失敗（BOOT-1 後 `--print` 即呼叫模型之必然結果）。當時先行修正為走 `tests/common/mod.rs` echo mock（與 from_pr 相同修法）。
- **rebase 揭露**：develop 在本分支開發期間由 `INTEGRATE-fix-6b380ba`（7c76e0c＋401fe77）以相同手法修掉同一問題（推測為整合流程發現的同一隱患）。本分支 rebase 至 401fe77 時該檔僅餘空白行與註解差異，已合併消解；最終 diff 相對 develop 僅含註解差異。行為斷言未放寬、未改動。
- 乾淨環境全量重跑（rebase 後最終樹）：**220 passed / 0 failed**。
- 其餘既有測試未動。

## 真實端點 smoke（`http://127.0.0.1:4000`，僅模型名，無 token）

### `ommd --list-models`
```
NVIDIA-Nemotron-3-Super-120B-A12B
gpt-oss-120b
Mistral-Large-3-675B-Instruct-2512
gemma-4-31B-it
```
exit=0。內容與 `/v1/models` 一致，非寫死。

### `ommd --model gemma-4-31B-it --print "請只回答數字：1+1=?"`
```
2
```
exit=0。

### `ommd --model gpt-oss-120b --print "請只回答數字：1+1=?"`
```
2
```
exit=0。

### `ommd --model no-such-model-xyz --print "hi"`
```
ommd: model 'no-such-model-xyz' is not available at this endpoint. Available models:
  NVIDIA-Nemotron-3-Super-120B-A12B
  gpt-oss-120b
  Mistral-Large-3-675B-Instruct-2512
  gemma-4-31B-it
```
exit=1；stderr 含可用清單；無 token、無 panic。

### 互動模式 `/model`（piped stdin）
```
> /model
Available models (* = current):
* NVIDIA-Nemotron-3-Super-120B-A12B
  gpt-oss-120b
  Mistral-Large-3-675B-Instruct-2512
  gemma-4-31B-it
> /model gemma-4-31B-it
Model switched to gemma-4-31B-it
> 請只回答數字：1+1=?
2
> /exit
Goodbye!
```
exit=0。（目前模型顯示為 `NVIDIA-Nemotron-3-Super-120B-A12B` 係開發機 `ANTHROPIC_MODEL` 環境變數 fallback，符合 BOOT-1 fallback 鏈設計。）

## 失敗與重跑紀錄
- 初版測試參數順序錯誤（`--print --model …`，clap 無法解析）→ 改為 `--model X --print …` 後全綠。
- 乾淨環境首次全量跑出 `name_128_chars_accepted` 失敗（見上「既有測試修正」），修正後乾淨環境 220/0。
- 無 flaky 重跑事件。
