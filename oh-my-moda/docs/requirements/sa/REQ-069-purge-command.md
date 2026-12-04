# 功能說明
`claude purge [path]` 子命令從本機永久刪除指定專案的 Claude Code 資料：會話逐字稿（transcripts）、任務（tasks）、檔案歷史（file history），以及 `~/.claude.json` 中該專案的項目。只影響本機，不涉及遠端服務。這是 oh-my-moda 資料生命週期管理的一部分：使用者必須能徹底清除其專案的 AI 工作痕跡。

# Claude Code 行為（來源）
基於 `claude purge --help` 實際輸出：
- `claude purge [path]`：刪除指定專案路徑對應的本機 Claude Code 資料；`path` 省略時預設為當前目錄。{: .claude-help}
- `--all`：刪除所有專案的資料；與 `[path]` 互斥。{: .claude-help}
- `--dry-run`：只列出將被刪除的項目，不實際刪除。{: .claude-help}
- `-i, --interactive`：逐項詢問是否刪除。{: .claude-help}
- `-y, --yes`：跳過確認提示。{: .claude-help}

# 使用者故事
作為開發者，我希望在離開或移交專案時能徹底刪除該專案在本機的 AI 工作紀錄（會話、任務、檔案歷史），以保護隱私並符合資料最小化原則。

# 功能需求 (FR)
- FR-069-01：系統必須實作 `claude purge [path]`，`path` 預設為當前工作目錄；刪除對象為：該專案的 transcripts、tasks、file history，以及 `~/.claude.json` 中該專案的項目條目。
- FR-069-02：系統必須實作 `--all`：刪除本機所有專案的上述資料；與 `[path]` 同時指定時必須報錯退出。
- FR-069-03：系統必須實作 `--dry-run`：輸出將刪除的項目清單（路徑與類別），不刪除任何檔案，不修改 `~/.claude.json`。
- FR-069-04：系統必須實作 `-i, --interactive`：逐項詢問（y/N），預設不刪除。
- FR-069-05：系統必須實作 `-y, --yes`：跳過所有確認；未給 `-y` 且非 `--dry-run` 時必須顯示摘要並要求確認，非互動環境下拒絕執行（不得靜默刪除）。
- FR-069-06：刪除前必須解析 `[path]` 為絕對路徑並正規化（符號連結、尾隨斜線），以確保比對到正確的專案條目；路徑不存在時報錯而非建立。
- FR-069-07：操作完成必須輸出刪除摘要（刪除項目數、釋放空間估計、失敗項目與原因）。

# 非功能需求 (NFR)
- NFR-069-01：本命令只刪除本機資料，絕不發起網路請求。
- NFR-069-02：刪除 `~/.claude.json` 時必須先備份（寫入暫存副本），失敗時還原，避免 JSON 損毀導致所有專案設定遺失。
- NFR-069-03：檔案刪除失敗（權限不足、被佔用）不得中斷其餘項目；全部失敗項彙總於結尾報告，退出碼非零。
- NFR-069-04：`--dry-run` 輸出的項目清單必須與實際執行時將刪除的清單一致（同一程式路徑，僅跳過 unlink/write）。

# 驗收條件（可測試）
- AC-069-01：建立含假資料的測試專案後執行 `ommd purge <path> --dry-run`，輸出列出 transcripts/tasks/file history/`~/.claude.json` 項目，且 `~/.claude.json` 內容與執行前逐位元組一致。
- AC-069-02：執行 `ommd purge <path> -y` 後，該專案的 transcripts/tasks/file history 目錄不存在，`~/.claude.json` 不含該專案條目，其他專案條目不受影響。
- AC-069-03：`ommd purge --all --dry-run` 列出所有專案項目；實際 `--all -y` 後 `~/.claude.json` 不含任何專案條目。
- AC-069-04：非互動環境（stdin 非 TTY）執行 `ommd purge <path>`（無 -y/--dry-run）必須以非零退出且不刪除任何檔案。
- AC-069-05：`ommd purge /nonexistent -y` 以非零退出並輸出明確錯誤；`ommd purge --all <path> -y` 以非零退出並說明互斥。

# 相依
- REQ-010-session-resume（transcripts 的產生端，purge 的刪除對象）。
- REQ-011-config-layers（`~/.claude.json` 的定位與層級模型）。
- 檔案歷史（file history）由 REQ-009-context-compaction／shadow git 機制產生。

# 建議里程碑
M2 — 資料清除屬於隱私/合規面，應在正式對外發佈前完成；可與 doctor 命令同批交付。

# 開放問題
- 是否需要支援遠端（如雲端同步的會話）清除，或僅限本機？（本 REQ 範圍僅本機。）
- 刪除後是否需留下稽核記錄（例如 `~/.claude/purged.log`），或刻意完全無痕？
- `~/.claude.json` 備份的保留策略（保留幾份、保留多久）？
