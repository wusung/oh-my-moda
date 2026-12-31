# 功能說明
`--dry-run` 選項讓 ommd 在呼叫 MCP 伺服器時僅模擬執行，不會真正執行命令，用於測試和驗證 MCP 配置而不產生副作用。

# Claude Code 行為（來源）
基於官方文件 https://code.claude.com/docs/en/tools-reference（2026-12-05 讀取）：
- `--dry-run`：模擬 MCP 伺服器執行，不會實際運行命令；僅用於驗證配置和連線。
- 在 ommd 中，此選項應該讓所有 MCP 相關的 tool calls 被攔截並返回模擬成功結果，而不進行實際 I/O 或系統變更。

# 使用者故事
作為開發者，我希望在設定 MCP 伺服器時能先以 `--dry-run` 模式執行 ommd，以確保配置正確且不會誤觸遠端服務或執行破壞性命令。

# 功能需求 (FR)
- FR-210-01：當指定 `--dry-run` 時，所有 MCP 伺服器的 tool calls 必須被模擬，不實際發送請求至 MCP 伺服器。
- FR-210-02：模擬應返回預設成功結果（如空回應或成功狀態），使後續程式邏輯能繼續執行而不因錯誤中斷。
- FR-210-03：`--dry-run` 不應影響非 MCP 工具（如 Read、Write、Bash 等）的執行；它們應正常運作。
- FR-210-04：系統必須在診斷或日誌中顯示該次呼叫為 dry-run 模式，以便除錯。
- FR-210-05：`--dry-run` 與 `--print` 等其他選項併用時，應保持其各自行不衝突。

# 非功能需求 (NFR)
- NFR-210-01：啟動時檢查 `--dry-run` 標旗不得增加超過 10ms 的開銷。
- NFR-210-02：干-run 模式不得改變 ommd 的內部狀態（如 session 記憶、設定），僅影響 MCP 呼叫的外部行為。

# 驗收條件（可測試）
- AC-210-01：在有效 MCP 配置下，執行 `ommd --dry-run --mcp-config /path/to/config.json --print "test"` → 程式應正常退出，且不會產生任何實際的 MCP 請求（可透過網路監控或伺服器日誌驗證）。
- AC-210-02：同條件下，模擬的回應應為成功（例如空 JSON 或預設成功訊息），使後續 `--print` 能輸出內容而不報錯。
- AC-210-03：未指定 `--mcp-config` 但有 `--dry-run` 時，程式仍應正常啟動且不嘗試連線任何 MCP 伺服器。
- AC-210-04：將 `--dry-run` 移除後，相同 MCP 配置應恢復真實呼叫（若伺服器可達）。

# 相依
- REQ-066-mcp-subcommand.md（MCP 伺服器管理子命令）
- REQ-052-strict-mcp-config.md（strict-mcp-config 選項）

# 建議里程碑
M2 — 與 MCP 相關功能同批實作。

# 開放問題
- 是否應該提供不同程度的 dry-run（例如僅模擬讀取而非寫入）？需 PM 與 lead 裁決。
- dry-run 模式下是否應該仍允許讀取本地檔案（如 AGENTS.md、settings.json）？目前設計為不影響非 MCP 工具，因此應該允許。

# 變更紀錄
- 2026-12-06：初版。依據 ommd --help 中 `--dry-run` 說明撰寫。

# 2026-12-31 D-356 處置：移除（取代本文 FR、AC）

- CC 沒有頂層 `--dry-run`（CC 2.1.358 實測：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/d-356/out/dryrun.txt`：`error: unknown option '--dry-run'`，rc=1）。本文引用的 tools-reference 頁現在沒有此旗標。
- ommd 現況：`cli/src/args.rs` 有宣告，沒有讀取端，MCP 呼叫照常真實執行。
- FR-210-06：移除頂層 `--dry-run`；帶入時視為未知參數（解析錯誤），不得靜默真實執行。`plugin`、`purge` 等子命令自己的 `--dry-run` 不變。
- AC-210-05：`ommd --dry-run -p x` → 非 0 結束、模型請求 0 次。對照：`ommd project purge --dry-run` 照常只列出。
- 相依：REQ-050 的「`--restricted` 與 `--dry-run` 可併用」與 AC-050-12 的該半句隨之失效。
