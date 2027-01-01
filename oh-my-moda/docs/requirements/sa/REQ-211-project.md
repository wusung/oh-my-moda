# 功能說明
`--project <PROJECT>` 選項允許使用者指定專案名稱，用於決定 auto-memory 目錄與記憶檔案的位置（覆寫預設的當前目錄或 Claude Code 編碼規則）。

# Claude Code 行為（來源）
基於官方文件 https://code.claude.com/docs/en/tools-reference（2026-12-05 讀取）：
- `--project`：設定用於 memory 操作的專案識別符，影響 `~/.claude/projects/<project-slug>/memory/` 路徑的產生。
- 在 Claude Code 中，此選項會改變 auto-memory 的存放位置，使不同專案的記憶隔離。

# 使用者故事
作為在多個專案間切換的開發者，我希望能透過 `--project` 指定記憶所屬的專案，以免不同專案的 auto-memory 相互干擾。

# 功能需求 (FR)
- FR-211-01：`--project` 所指定的字串必須作為專案 slug（經 Claude Code 編碼：非 `[A-Za-z0-9]` 字元替換為 `-`），用於構建 auto-memory 路徑 `~/.claude/projects/<slug>/memory/`。
- FR-211-02：未指定 `--project` 時，依 REQ-178 FR-178-04 導出：git repo 內用 repo 根（最近含 `.git` 的祖先目錄），非 git 目錄用當前工作目錄；與 `ommd memory` 子命令行為相同。
- FR-211-03：該選項應僅影響 memory 相關操作（如 `ommd memory` 子命令、auto-memory 寫入/讀取），不得改變其他功能的工作目錄或專案偵測。
- FR-211-04：專案名稱必須符合檔案系統路徑安全規範，系統在產生路徑前應做適當清理（替換非英數字元為 `-`）。

# 非功能需求 (NFR)
- NFR-211-01：專案名稱解析必須在啟動時完成，增加開銷不超過 5ms。
- NFR-211-02：錯誤的專案名稱（如含路徑分隔符嘗試遍歷）應被清理後使用，不得導致路徑遍歷或安全問題。

# 驗收條件（可測試）
- AC-211-01：執行 `ommd --project my-project --print "test"` → 應建立或使用 `~/.claude/projects/my-project/memory/` 目錄作為 memory 存放位置（可透過 `ommd memory list` 驗證）。
- AC-211-02：未指定 `--project` 時，memory 目錄的 key 由 **git repo root**（最近含 `.git` 的祖先目錄；worktree 的 `.git` 檔案亦計，複用 `claude_md.rs::find_project_root` 邏輯）以 CC 編碼（非 `[A-Za-z0-9]` → `-`）導出；非 git repo 以 cwd 為根（非 `[A-Za-z0-9]` 一律換成 `-`，REQ-178 FR-178-04；非 git 目錄以 cwd 編碼對照 AC-178-12）。例：repo 根 `/home/u/ws/oh-my-moda`，在其子目錄 `…/oh-my-moda/crates` 執行 → `-home-u-ws-oh-my-moda`；非 git 目錄 `/home/u/my.proj_v2` → `-home-u-my-proj-v2`。只取目錄名（`oh-my-moda`）不符。
- AC-211-03：指定包含特殊字元的專案名稱（如 `my project@test`）後，所產生的 slug 應為 `my-project-test`，且 memory 路徑正確。
- AC-211-04：變更 `--project` 後，後續的 `ommd memory` 操作應作用於新指定的專案目錄。

# 相依
- REQ-008-memory.md（memory／AGENTS.md 功能）
- REQ-010-session-resume.md（session resume 與 memory 相關）

# 建議里程碑
M1 — 為基本 memory 功能的延伸。

# 開放問題
- 是否應該允許 `--project` 接受完整路徑而非仅 slug？需 PM 裁決。
- `--project` 與環境變數 `OMMD_PROJECT` 是否應該互斥或有優先順序？需文件說明。

# 變更紀錄
- 2026-12-06：初版。依據 ommd --help 中 `--project` 說明撰寫。
- 2026-12-20：依 PM 要求（SA-211 rc.6 重驗）修正 AC-211-02 例句：由只取目錄名改為 cwd 完整路徑編碼（非英數字元換 `-`），與 FR-211-02 及 Claude Code 一致。
- 2027-01-01：FR-211-02、AC-211-02 改依 REQ-178 FR-178-04（git repo 根）。
