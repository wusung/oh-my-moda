# 功能說明
`--fork-session` 旗標搭配 `--resume` 或 `--continue` 使用時，在恢復工作階段（session）的同時建立一個新的 session ID，而不沿用原會話的 ID。原會話維持不變，新會話完整繼承原會話的對話歷史，之後兩個會話各自獨立演進。等同於「從當前對話分叉出一條新分支」。

# Claude Code 行為（來源）
基於 `claude --help` 顯示的選項（原文）：
- `--fork-session`：When resuming, create a new session ID instead of reusing the original (use with --resume or --continue).{: .claude-help}

注意：本功能與 REQ-038-fork-session 描述的 `--fork-id`（oh-my-moda 自有擴充、`claude --help` 未列出）不同；本 REQ 對應的是 Claude Code 官方的 `--fork-session` 旗標。

# 使用者故事
作為開發者，我希望能在恢復某個對話的同時分叉出一個新的獨立會話，以便在不污染原始會話的情況下嘗試另一種解法，並能事後比較兩個會話的走向。

# 功能需求 (FR)
- FR-061-01：系統必須接受 `--fork-session` 參數，且必須與 `--resume <id|name>` 或 `--continue` 併用才生效。
- FR-061-02：當 `--fork-session` 生效時，系統必須建立一個新的 session ID，而非沿用原會話 ID；原會話的歷史記錄、狀態與檔案不得被修改。**例外（PM 2026-12-23，docs/acceptance/SA-081.md #4）**：載入原會話時，可更新其紀錄檔的 `runs` 與 `last_used_unix`，這兩個欄位是使用紀錄，不是會話內容；其他欄位與逐字稿必須不變。
- FR-061-03：新會話必須完整繼承原會話的對話上下文（可繼續原有任務）。
- FR-061-04：若未提供 `--resume` 或 `--continue`，系統必須回報警告（例如 `Warning: --fork-session has no effect without --resume or --continue`），且不建立新會話。
- FR-061-05：新會話建立後，使用者後續輸入只作用於新會話；原會話可透過 `claude --resume <原 ID>` 再次進入。

# 非功能需求 (NFR)
- NFR-061-01：建立分叉會話的延遲不得超過 500ms（不含模型首次回應時間）。
- NFR-061-02：分叉後原會話資料必須完整保留（不執行任何覆寫或刪除）。
- NFR-061-03：新舊兩個 session ID 必須都能被 `claude --resume` 列舉與選擇。

# 驗收條件（可測試）
- AC-061-01：先以 `claude -p "test prompt A"` 建立會話並記下其 session ID `<id>`；再執行 `claude --resume <id> --fork-session -p "test prompt B"`，完成後以 `claude --resume` 列出會話清單，應同時存在原 `<id>` 與一個新 ID，且新會話包含 A、B 兩則內容。
- AC-061-02：執行 `claude --resume <id> --fork-session -p "test"` 後，`claude --resume <id> -p "again"` 進入的仍是原會話，其歷史不包含 B 之後的分叉內容。分叉前後，原會話的逐字稿逐位元組相同，紀錄檔除 `runs`、`last_used_unix` 外相同。
- AC-061-03：執行 `claude --fork-session -p "test"`（未搭配 `--resume`/`--continue`），系統回報警告且不建立新會話，退出碼為 0 或依原指令語意決定。

# 相依
- 會話持久化機制（session transcript 儲存與載入）
- `--resume` / `--continue` 會話恢復機制（見 REQ-010-session-resume）

# 建議里程碑
M2 — 會話管理進階功能，建議於基本 resume 能力完成後實作

# 開放問題
- 分叉後的新 session ID 應如何顯示給使用者（僅在輸出中列印，還是寫入 logs）？
- 若原會話正在其他行程中執行（背景會話），分叉是否允許？
- 分叉會話是否應在 `--resume` 清單中以名稱標記（如 `<name> (fork)`）？

# 變更紀錄
- 2026-12-23：依 PM 裁決（/home/ubuntu/Workspace/oh-my-moda/handoff/V080-spec-clarify-sa.md 第 7 項）補 FR-061-02 的例外與 AC-061-02 的比對方式。例外為 ommd 自訂；CC 文件寫原會話「unchanged on disk」。
