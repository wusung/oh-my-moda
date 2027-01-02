# apiKeyHelper 動態憑證（REQ-181）

`apiKeyHelper` 是 settings 鍵，指定一個 shell 命令，在請求前動態產生 API 憑證。適用於需要從外部系統（例如 1Password、AWS Secrets Manager）即時取得金鑰的情況。憑證僅存在於記憶體中，不寫入磁碟。

## 設定

```json
{
  "apiKeyHelper": "/bin/sh -c 'op read op://Vault/api-key'"
}
```

| 項目 | 說明 |
|---|---|
| 鍵名 | `apiKeyHelper` |
| 值 | shell 命令字串，由 `/bin/sh -c` 執行 |
| 未設定 | 不啟用 helper，退回其他憑證來源 |
| 純空白 | 視為未設定（FR-181-01） |
| 平台 | 僅 Unix `/bin/sh -c`（FR-181-02）；Windows 不實作 `cmd /c`（OQ-6），編譯用 stub，運行回錯誤 |
| 設定來源 | 僅 `managed`、`user`、`custom`（`OMMD_SETTINGS_FILE`）層執行；`project`、`project-local` 不執行（FR-181-07） |

## 快取與 TTL

- helper 輸出僅存記憶體快取，不寫入磁碟。
- 預設 TTL：5 分鐘（FR-181-03）。
- `CLAUDE_CODE_API_KEY_HELPER_TTL_MS` 環境變數可覆寫 TTL（毫秒），接受科學記號（如 `2e5`）與底線分隔（如 `300_000`）；解析失敗或超出 `u64` 範圍則用預設值（不得 panic）。
- TTL 過期後，下一次請求會重新執行 helper。

## Single-flight（FR-181-10）

同一快取週期內，多個並發請求同時快取 miss 時，helper 只執行一次；其餘請求阻塞於執行鎖，之後命中快取。失敗結果也快取，讓排隊請求共享同一次失敗，不重複執行 helper。

## 執行與逾時

- 執行逾時上限：30 秒（NFR-181-05）。
- 逾時以 process group（`setsid` 建立新行程群組，`killpg` 呼 `SIGKILL`）殺整組，含孫行程。
- 三次嘗試間固定 100ms 間隔（OQ-1）。
- 執行失敗回明確錯誤，不落回其他憑證來源（FR-181-05）。
- helper 執行超過 10 秒於 debug log 印慢速警告（FR-181-06）。

## 日誌與安全

- 每次執行於 debug log 記錄原因（initial／ttl／401／403／jwt-expired）、來源層級、耗時與結果（ok/fail），不記錄憑證內容（FR-181-09）。
- helper 的 stdin 設為 `Stdio::null()`，不連任何東西（FR-181-02、NFR-181-01）。
- 憑證不得經 argv 傳遞，不得寫入磁碟快取，debug/error 訊息不得含 helper 輸出。
- project-scoped 來源忽略 helper 時，stderr 印一行 `apiKeyHelper ignored (project-scoped source requires trust)`，且 `--debug-file` 記錄（FR-181-07）。
- 除錯：加上 `--debug-file <檔案>` 執行，除錯紀錄列出原因與耗時，不含值。

## 優先順序

金鑰來源優先序（FR-181-08；D-242 隔離）：

1. `model.api_key`（設定檔 `providers.<id>.apiKey` 或相容鍵 `model.api_key`）
2. `ANTHROPIC_AUTH_TOKEN`（環境變數）
3. `ANTHROPIC_API_KEY`（環境變數）
4. `apiKeyHelper`（shell 命令）
5. `MODA_API_KEY`（環境變數）

apiKeyHelper 位於第 4 項：前面來源皆無金鑰時才執行；執行失敗不落回第 5 項 `MODA_API_KEY`。

## 使用範例

```bash
# 在 user settings (~/.ommd/settings.json) 設定
{
  "apiKeyHelper": "/bin/sh -c 'op read op://Vault/api-key'"
}

# 覆寫 TTL 為 10 分鐘
export CLAUDE_CODE_API_KEY_HELPER_TTL_MS=600000

# 檢查 helper 是否被忽略（project-scoped 來源）
ommd --debug-file /tmp/ommd-debug.log -p "測試"
```

（對應 REQ-181、FR-181-01～12；v0.12.0 起，尚未出版。）
