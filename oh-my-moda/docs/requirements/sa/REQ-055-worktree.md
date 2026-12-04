# 功能描述
w, --worktree [name] 選項允許 Claude Code 為此會話創建一個 git worktree，這使得用戶可以在獨立的工作樹上進行操作，而不影響主工作樹。

# Claude Code 行為（含來源）
當指定 `--worktree [name]` 或其縮寫 `-w [name]` 時，Claude Code 會創建一個新的 git worktree。如果提供了 [name] 參數，則使用該名稱來命名工作tree；如果未提供名稱，則可能自動生成名稱。此功能允許在不切換分支的情況下同時工作於多個工作tree。【來源: claude --help】{: .claude-help}

# 使用者故事
作為一個需要在多個分支或修改之間切換的開發者，我想要能夠快速創建 git worktree 來隔離我的工作，這樣我就可以在不影響主工作樹或當前分支的情況下進行實驗或同時處理多個任務。

# 功能需求 (FR)
FR-055-01: 系統必須接受 `-w` 或 `--worktree` 選項，可選地跟隨名稱參數
FR-055-02: 當指定 `--worktree [name]` 時，系統必須創建一個新的 git worktree
FR-055-03: 如果提供了名稱參數，系統必須使用該名稱來命名工作tree
FR-055-04: 系統必須在新創建的工作tree中正常運行 Claude Code 的功能

# 非功能需求
NFR-055-01: git worktree 的創建不應該顯著增加啟動時間
NFR-055-02: 功能應該適當處理 git 儲存庫不可用或無效的情況
NFR-055-03: 創建的工作tree應該是標準的 git worktree，可以使用標準 git 命令進行操作

# 驗收條件（可測試）
AC-055-01: 在一個 git 儲存庫中，執行 `claude --worktree myworktree --print "test"` 應該成功創建名為 "myworktree" 的工作tree並執行命令
AC-055-02: 在一個 git 儲存庫中，執行 `claude -w --print "test"` 應該成功創建工作tree（名稱可能自動生成）並執行命令
AC-055-03: 執行後，使用標準 git 命令（如 `git worktree list`）應該能夠看到新創建的工作tree
AC-055-04: 在新工作tree中，基本的 Claude Code 功能（如讀取文件、執行命令）應該正常工作

# 相依
- git 整合系統（必須能夠創建和管理 git worktree）
- 會話管理系統（必須能夠在新工作tree中正常運行）

# 建議里程碑
M2 - 這是一個 git 整合特性，建議在基礎功能穩定後添加

# 開放問題
- 工作tree名稱應該如何自動生成（如果未提供）？
- 是否應該允許指定工作tree的路徑，而不僅僅是名稱？
- 系統應該如何處理工作tree的清理或移除？