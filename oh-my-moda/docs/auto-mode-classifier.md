# Auto mode 權限分類器（REQ-180）

ommd 的 auto mode 權限分類器用於判定工具動作是否安全可放行。與 Claude Code 不同，ommd 的分類器**不限定使用 Claude 系列模型**：任意 moda 端點可服務的模型皆可作為分類器模型。這是 ommd 對 Claude Code 的平台例外（moda 端點不提供 Claude 模型），見 AGENTS.md「產品原則例外聲明」。

## 分類器模型選擇

- 預設：使用目前 session 的主模型（`--model` / settings `model` / `OMMD_MODEL` 解析後的 effective 主模型）。ommd 不引入 Claude Code 的 Sonnet 5 預設（moda 無此模型）。
- 指定：以環境變數 `CLAUDE_CODE_AUTO_MODE_MODEL` 指定完整模型 ID（moda 端點的模型 ID 亦可）。該變數可由 shell 環境或 settings 檔的 `env` 區塊提供；解析優先序：**shell 環境變數 ＞ settings `env` 區塊**。
- 值為空字串或純空白時視為未設定（落回主模型），並於 debug log 記錄忽略原因。
- 指定的模型名稱原樣送至端點，不做 alias 展開、不做 Claude 模型對應。

設定範例（shell）：
```sh
export CLAUDE_CODE_AUTO_MODE_MODEL=nemotron
ommd --permission-mode auto "請列出目前目錄"
```

設定範例（`~/.claude/settings.json` `env` 區塊）：
```json
{
  "env": {
    "CLAUDE_CODE_AUTO_MODE_MODEL": "nemotron"
  }
}
```

## 分類器失敗行為（fail-closed）

分類器請求失敗（模型不存在／404、服務不可用／5xx、網路錯誤、逾時、回應無法解析、無 verdict）時，該動作**必須被拒絕（不執行）**，不得因分類器失敗而放行：

- 互動 session：顯示含模型名稱與「無法判定此動作的安全性」等語意的訊息，並退回「詢問使用者」路徑；若設 `permissions.denyInsteadOfPrompting` 則直接拒絕。
- `-p`／SDK 非互動：動作不執行、結果 `is_error: true`、退出碼 1（REQ-124 行為）。
- 分類器失敗不得觸發任何放寬（不得改為 default 放行、不得跳過檢查）。

錯誤訊息必須含：(i) 分類器模型名稱；(ii) 失敗類別（模型不存在／服務不可用／逾時／回應無法解析）；(iii) 指引（指定可用模型，或移除 `CLAUDE_CODE_AUTO_MODE_MODEL` 以改用主模型）。

## 與主對話隔離

分類器請求與主對話請求相互獨立：分類器的失敗、逾時、重試不得終止或污染主對話的請求生命週期；分類器的系統提示與工具 schema 不得注入主對話。

## 可稽核性（`--debug-file`）

以 `--debug-file <path>` 啟動時，每次分類器判定皆寫入 debug log，欄位含 `classifier_request_started`、`model=<名>`（實際使用的模型）與 `classifier_request_<result>`（判定結果：allow／deny／error），以及耗時與（error 時）錯誤類別。紀錄不含 API key、token 或完整工具參數中的機密值。

例：
```
classifier_request_started session=<id> model=nemotron tool=bash args={command}
classifier_request_allow session=<id> model=nemotron duration_ms=120
classifier_request_error session=<id> model=nonexistent-model error=模型不存在 duration_ms=50
```

## 狀態可見（`/status`）

`/status` 顯示分類器使用的模型（與主模型分開顯示）；若 `CLAUDE_CODE_AUTO_MODE_MODEL` 被忽略，亦顯示忽略原因。ommd 不實作 server-side classifier review，`/status` 不顯示 `Auto mode server` 列（moda 無此服務）。

## 文件說明

ommd 文件與錯誤訊息不宣稱「auto mode 需要 Claude 模型」。失敗時的指引為「指定一個 moda 提供的模型」，而非「改用 Claude」。

未設 `CLAUDE_CODE_AUTO_MODE_MODEL` 且 auto mode 未啟用時，行為與現行完全一致（NFR-180-05 向後相容；NFR-180-02 零額外主路徑成本）。

## 相依

- REQ-002 權限模式總框架（auto mode 的載體）
- REQ-067 auto mode 本體／規則設定
- REQ-124 `-p`／SDK 無法核實 → `is_error: true`＋exit 1
- REQ-128 denyInsteadOfPrompting
- REQ-153 `decide()` 矩陣（分類器 verdict 作為決策輸入）
