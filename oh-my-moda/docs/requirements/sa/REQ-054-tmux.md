# 功能描述
--tmux 選項允許 Claude Code 創建一個 tmux 會話來管理工作區，這使得用戶可以在同一個 terminal 視窗中同時運行多個命令狀態或會話。

# Claude Code 行為（含來源）
當指定 `--tmux` 時，Claude Code 會自動創建或連接到一個 tmux 會話，並在該會話中運行。這使得用戶可以利用 tmux 的功能來分割視窗、切換會話等，同時仍然使用 Claude Code 的 AI 編程協助。【來源: claude --help】{: .claude-help}

# 使用者故事
作為一個經常使用 tmux 來管理多個 terminal 會話的開發者，我想要 Claude Code 能夠自動與 tmux 整合，這樣我就可以在熟悉的 tmux 環境中使用 Claude Code 的功能，而不需要手動切換或配置。

# 功能需求 (FR)
FR-054-01: 系統必須接受 `--tmux` 選項作為啟動參數
FR-054-02: 當指定 `--tmux` 時，系統必須創建或連接到一個 tmux 會話
FR-054-03: 系統必須在 tmux 會話中正常運行 Claude Code 的所有功能
FR-054-04: 系統應該適當地處理 tmux 未安裝或不可用的情況

# 非功能需求
NFR-054-01: tmux 整合不應該顯著增加啟動時間
NFR-054-02: 功能應該與現有的 terminal 管理正常互動
NFR-054-03: 在 tmux 可用的環境中，功能應該可靠地工作

# 驗收條件（可測試）
AC-054-01: 在已安裝 tmux 的系統上，執行 `claude --tmux --print "test"` 應該成功創建或連接到 tmux 會話並執行命令
AC-054-02: 在未安裝 tmux 的系統上，執� `claude --tmux --print "test"` 應該提供適當的錯誤訊息或回退到普通模式
AC-054-03: 執行 `claude --tmux` 後，用戶應該能夠使用 tmux 功能來管理 Claude Code 會話（如分割視窗、切換等）

# 相依
- tmux 檢測和整合系統（必須能夠檢測 tmux 是否可用並適當地整合）
- 會話管理系統（必須能夠在 tmux 環境中正常工作）

# 建議里程碑
M2 - 這是一個 terminal 整合特性，建議在基礎功能穩定後添加

# 開放問題
- 系統應該如何具體整合到 tmux？是創建新會話、連接現有會話還是其他方式？
- 是否應該允許指定 tmux 會話名稱或其他參數？
- 系統應該如何處理 tmux 和其他 terminal 多工器的衝突？

# 2026-12-31 D-356 處置：依 CC 實作（取代 FR-054-01～04、AC-054-01～03）

- 來源：https://code.claude.com/docs/en/cli-reference （「Create a tmux session for the worktree. Requires `--worktree`」，`--tmux=classic` 用傳統 tmux）；CC 2.1.358 實測（`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/d-356/out/tmux_noworktree.txt`、`tmux.txt`、`tmux2.txt`）。
- ommd 現況（讀碼）：`cli/src/app.rs` 只執行 `tmux new-session -A -s ommd-session` 開一個空 shell，結束後在原終端繼續跑；沒有 tmux 時只警告。
- FR-054-05：`--tmux` 沒有 `--worktree` → `Error: --tmux requires --worktree`，非 0。
- FR-054-06：建立（或沿用）worktree 後，在 tmux 會話 `<repo 目錄名>_worktree-<name>` 內、以 worktree 為目前目錄執行 ommd，其餘旗標沿用；同名會話存在時接上，不另開（`new-session -A`）。
- FR-054-07：沒有安裝 tmux → 結束碼 1，訊息指出安裝方式，不建立 worktree。（CC 實測訊息 `Error: tmux is not installed. Install tmux with: sudo apt install tmux`；該次 worktree 名稱 z 未建立。）
- FR-054-08（ommd 自訂，PM 2026-12-31 核准：避免留下多餘 worktree 與失敗卻回報成功）：不是終端機時（含 `-p`、管線）→ 非 0 並說明，不建立 worktree。CC 2.1.358 實測會先建立 worktree，印 `open terminal failed: not a terminal`，結束碼 0；SA 認為屬缺陷，不建議照抄。
- `--tmux=classic`：接受；ommd 只支援傳統 tmux，不做 iTerm2 原生分頁。
- AC-054-04：PTY 中 `ommd -w x --tmux` → `tmux list-panes -a` 有會話 `<repo>_worktree-x`，目前目錄是 `.claude/worktrees/x` 對應的 ommd worktree；再跑一次沒有多出會話。
- AC-054-05：`ommd --tmux` → FR-054-05 訊息。PATH 沒有 tmux 時 `ommd -w z --tmux` → 非 0 且沒有 worktree z。對照：拿掉 `--tmux` → worktree z 建立。
