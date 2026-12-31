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

## 認證（D-356 PR-3；PM、triage 2026-12-31）

- CC 2.1.358 實測（假金鑰，`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/d-356/out/tmux-auth.txt`）：
  - 呼叫 `tmux new-session -A -s <名稱>` 時的 `-e` 只帶 `CLAUDE_CODE_TMUX_*` 與空的 `ANTHROPIC_PROFILE`、`ANTHROPIC_CONFIG_DIR`；金鑰值沒有出現在任何 tmux 參數。
  - 沒有既有 tmux server：內層行程繼承到 `ANTHROPIC_API_KEY`，可用。
  - 已有不含金鑰的 tmux server：內層行程沒有 `ANTHROPIC_API_KEY` 與 `ANTHROPIC_BASE_URL`，仍建立 worktree，畫面顯示 `Not logged in · Run /login`。
- **FR-054-09 不傳遞金鑰：** 任何認證值都不進 tmux 的參數（含 `-e` 與要執行的命令列）、不寫入暫存檔、不改 tmux 的全域或會話環境；使用預設的 tmux socket。
- **FR-054-10 啟動前檢查認證來源（ommd 自訂）：** 在建立 worktree 與呼叫 `tmux new-session` 之前判斷內層行程能否取得認證。可以用：憑證庫（`ommd auth login`）、`setup-token` 的長效憑證、設定檔的 `providers.<id>.apiKey`／`model.api_key`（含 `--settings` 指定的檔與設定檔 `env` 區塊提供的變數），以及日後支援的 `apiKeyHelper`。只有啟動行程的環境變數（`OMMD_AUTH_TOKEN`、`OMMD_API_KEY`、`ANTHROPIC_AUTH_TOKEN`、`ANTHROPIC_API_KEY`、`MODA_API_KEY`）時：結束碼 1，不建立 worktree，不開 tmux 會話。不依 tmux server 是否已存在而不同。
  - 訊息：`Error: --tmux cannot use credentials from environment variables (<變數名>); run 'ommd auth login' first`。只寫變數名稱，不寫值。
  - 與 CC 不同：CC 沒有這項檢查，結果取決於 tmux server 是否已存在。
- AC-054-06（FR-054-10）：隔離 HOME、只設 `OMMD_API_KEY=<假值 MARK-KEY>`，PTY 執行 `ommd -w k --tmux` → 結束碼 1、訊息含 `OMMD_API_KEY` 與 `ommd auth login`、不含 `MARK-KEY`；沒有 worktree k、沒有 tmux 會話。其他四個變數各一次，結果相同。
- AC-054-07（對照）：同一環境，金鑰改存在憑證庫（`ommd auth login`）或設定檔 `model.api_key`，不設環境變數 → 建立 worktree 與會話；內層送出的模型請求帶該金鑰（假端點核對）。兩者都有時（環境變數＋憑證庫）照常啟動。
- AC-054-08（FR-054-09）：以記錄參數的 `tmux` 包裝程式執行 AC-054-07 → 所有呼叫的參數不含金鑰值；`tmux show-environment -g` 與會話環境不含金鑰值。
- **OQ-054-1（PM 2026-12-31 裁決：採建議，見 FR-054-11）：** tmux server 已存在時，啟動行程的端點與模型變數不會進內層，端點只由環境變數指定時會把憑證庫的金鑰送到預設端點。
- **FR-054-11 傳遞端點與模型變數（ommd 自訂）：** `tmux new-session` 以 `-e <同名>=<值>` 傳下列變數，值取自啟動行程的環境。只傳這份清單：

  | 類別 | 變數 |
  |---|---|
  | 端點 | `OMMD_BASE_URL`、`ANTHROPIC_BASE_URL`、`OMMD_USAGE_ENDPOINT` |
  | 模型 | `OMMD_MODEL`、`ANTHROPIC_MODEL`、`OMMD_DEFAULT_OPUS_MODEL`、`ANTHROPIC_DEFAULT_OPUS_MODEL`、`OMMD_DEFAULT_SONNET_MODEL`、`ANTHROPIC_DEFAULT_SONNET_MODEL`、`OMMD_DEFAULT_HAIKU_MODEL`、`ANTHROPIC_DEFAULT_HAIKU_MODEL`、`CLAUDE_CODE_AUTO_MODE_MODEL` |

  - 不傳：任何認證變數（金鑰、token、憑證檔路徑與 file descriptor）、自訂標頭（`OMMD_CUSTOM_HEADERS`、`ANTHROPIC_CUSTOM_HEADERS`）、代理變數（`HTTP_PROXY`、`HTTPS_PROXY`、`ALL_PROXY`、`NO_PROXY` 及小寫）。
  - 啟動行程沒有設定的清單內變數以空值傳入（空值視同未設定），避免內層沿用 tmux server 上的舊值。
  - 端點三個變數的值帶帳密（userinfo）或 query 時：結束碼 1，訊息只寫變數名稱，不建立 worktree、不開會話。
  - 日後新增端點或模型變數時同步加入本清單。
- AC-054-09（FR-054-11）：先啟動一個帶 `OMMD_BASE_URL=<舊假端點>` 的 tmux server；啟動行程設 `OMMD_BASE_URL=<新假端點>`、`OMMD_MODEL=moda-x`、金鑰存憑證庫 → 模型請求只送到新端點且模型為 `moda-x`。啟動行程不設 `OMMD_BASE_URL` → 不送到舊端點。
- AC-054-10（FR-054-11）：啟動行程同時設 `OMMD_CUSTOM_HEADERS`、`HTTPS_PROXY` → `tmux` 呼叫的參數不含這兩個名稱。
- AC-054-11（FR-054-11）：`OMMD_BASE_URL=https://u:MARK-PW@host/`、`https://host/?k=MARK-Q` 各一次 → 結束碼 1、輸出不含 `MARK-PW`／`MARK-Q`、沒有 worktree。對照：`https://host/v1` → 啟動。
- **OQ-054-2（待 PM）：** `OMMD_SETTINGS_FILE`、`OMMD_MANAGED_SETTINGS_FILE` 只是路徑，但指定的檔可能含端點、模型或金鑰；不傳時內層讀到不同設定。SA 建議比照 FR-054-11 傳遞。
  - **PM 裁決（2026-12-31）：照建議。** 啟動行程有設的端點與模型變數以同名 `-e` 傳入（保持 REQ-184 依端點來源的判斷）；清單由 sa 逐一列明，認證變數、自訂標頭、代理變數不在其中。端點 URL 帶帳密或 query 字串 → 結束碼 1，訊息只寫變數名稱，不建立 worktree。驗收：既有 tmux server、端點只由環境變數指定、金鑰在憑證庫 → 模型請求送到該假端點，預設端點 0 個請求。tmux 版本不支援 `new-session -e` 時結束碼 1 並說明。
- 兩者都有時的注意：內層使用憑證庫或設定檔的金鑰，可能與外層環境變數指定的帳號不同。`docs/usage.md` 寫明。
- 2026-12-31：新增 FR-054-09、10、AC-054-06～08、OQ-054-1。
- 2026-12-31：OQ-054-1 裁決；新增 FR-054-11、AC-054-09～11、OQ-054-2。
