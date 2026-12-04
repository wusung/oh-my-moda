# 功能說明
`claude import [source]` 子命令從其他 AI 編碼工具（codex、gemini、cursor）匯入設定到 Claude Code，讓使用者從其他工具遷移時保留既有的設定與偏好。支援互動式選取、`--dry-run` 預覽、`--yes` 跳過互動確認。

# Claude Code 行為（來源）
基於 `claude import --help` 實際輸出：
- `claude import [source]`：`source` 為要匯入的來源代理（`codex`、`gemini`、`cursor`）。{: .claude-help}
- `--dry-run`：只顯示將匯入的內容，不寫入任何檔案。{: .claude-help}
- `-y, --yes`：跳過互動式選取器；在非互動模式下傳入 `--yes=<digest>`（digest 來自 `/import` 預覽）。{: .claude-help}

# 使用者故事
作為從其他 AI 編碼工具（Codex、Gemini、Cursor）遷移過來的開發者，我希望一鍵匯入既有設定，省去手動重建，以便快速在 Claude Code 上繼續工作。

# 功能需求 (FR)
- FR-068-01：系統必須實作 `claude import [source]`，`source` 支援 `codex`、`gemini`、`cursor`；未提供時啟動互動式選擇（列出偵測到的來源工具）。
- FR-068-02：系統必須實作 `--dry-run`：僅列出將匯入的項目（來源路徑、目標路徑、項目類型），不寫入任何檔案，退出碼 0。
- FR-068-03：系統必須實作 `-y, --yes`：互動模式下跳過確認提示；非互動（非 TTY）模式下必須以 `--yes=<digest>` 形式提供 digest，digest 不符時拒絕執行並以非零退出。
- FR-068-04：匯入前必須偵測來源工具是否存在（如 codex/gemini/cursor 的設定目錄或執行檔）；未偵測到時輸出明確訊息並以非零退出。
- FR-068-05：匯入不得覆寫 Claude Code 既有設定中使用者已自訂的項目；衝突時預設保留既有值並回報，除非提供強制旗標（若有）。
- FR-068-06：匯入完成後輸出摘要：匯入項目數、略過項目數與原因、任何需要使用者手動處理的項目。

# 非功能需求 (NFR)
- NFR-068-01：`--dry-run` 絕不可寫入任何檔案（含暫存檔），可用檔案系統快照驗證。
- NFR-068-02：從其他工具設定檔讀取的內容視為不可信輸入：解析時必須驗證結構、長度與路徑合法性，不得直接 eval 或任意執行其中的命令字串。
- NFR-068-03：匯入寫入的目標路徑必須限制在 Claude Code 設定範圍內（如 `~/.claude/`、專案 `.claude/`），不得寫入任意路徑。

# 驗收條件（可測試）
- AC-068-01：在含有 codex 設定的測試環境執行 `ommd import codex --dry-run`，輸出列出將匯入的項目且檔案系統無任何變更（`git status` clean）。
- AC-068-02：執行 `ommd import codex`（互動）時列出偵測到的來源；輸入確認後完成匯入並輸出摘要（匯入/略過數量）。
- AC-068-03：非互動環境（stdin 非 TTY）執行 `ommd import codex --yes`（無 digest）必須失敗並提示需要 `--yes=<digest>`；`--yes=<錯誤 digest>` 必須失敗且不寫入。
- AC-068-04：目標已有同名自訂設定時，`ommd import` 預設保留既有值並在摘要中標示「略過（已存在）」。
- AC-068-05：指定不存在的 source（如 `ommd import foobar`）必須以非零退出並列出合法 source 清單。

# 相依
- REQ-011-config-layers（匯入寫入使用者/專案層設定，需與合併順序一致）。
- REQ-030-hooks（匯入的 hooks 設定需與信任模型一致，未核准不得生效）。
- REQ-064-auth-command（來源工具若含憑證，不得匯入任何 token，僅匯入非敏感設定）。

# 建議里程碑
M2 — 遷移體驗屬於採用（adoption）路徑功能，非核心執行路徑；與第一個穩定版同時或稍後交付。

# 開放問題
- 各來源工具（codex/gemini/cursor）的設定檔對應表需以最新版本實測確認；本 REQ 未凍結對應細節。
- 憑證/token 類項目是否要求明確排除清單？（建議：一律不匯入，由使用者重新認證。）
- `--yes=<digest>` 中 digest 的演算法與顯示形式由實作者決定，但必須機器可解析、具防竄改性。
