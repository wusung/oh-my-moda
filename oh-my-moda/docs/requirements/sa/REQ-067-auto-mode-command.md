# 功能說明
`claude auto-mode` 子命令群組用於檢視、評估與重置「auto mode」（自動模式）的規則設定。auto mode 是權限系統的一種運作模式（見 `--permission-mode auto`），由 environment / allow / soft_deny / hard_deny 四類規則決定哪些工具呼叫可自動放行、哪些需詢問或直接拒絕。此子命令讓使用者與腳本不需啟動互動會話即可檢視生效中的設定、檢視內建預設規則、取得 AI 對自訂規則的回饋，以及把使用者設定檔中的 autoMode 區段移除以恢復預設。

# Claude Code 行為（來源）
基於 `claude auto-mode --help` 及各子命令的 `--help` 實際輸出：
- `claude auto-mode config`：以 JSON 印出目前生效的 auto mode 設定——使用者有設定的以使用者設定為準，否則以預設值。{: .claude-help}
- `claude auto-mode defaults [--label <prefix>]`：以 JSON 印出內建預設的 auto mode 規則，包含 environment、allow、soft_deny、hard_deny 四個類別；`--label <prefix>` 僅顯示 label 以該前綴開頭的規則（不分大小寫）。{: .claude-help}
- `claude auto-mode critique [--model <model>]`：對使用者自訂的 auto mode 規則取得 AI 回饋；`--model <model>` 指定用於評估的模型。{: .claude-help}
- `claude auto-mode reset [-y|--yes]`：透過移除使用者設定檔中的 autoMode 區段，將 auto mode 重置為預設值；`-y, --yes` 跳過確認提示。{: .claude-help}

# 使用者故事
作為開發者，我希望在啟用 auto mode 前能先檢視生效規則、了解預設規則與自訂差異，並能在規則失效時重置回預設，以便安全地放手讓 agent 自動執行。

# 功能需求 (FR)
- FR-067-01：系統必須實作 `claude auto-mode config`：輸出目前生效設定的 JSON；使用者設定有覆寫的欄位以使用者值為準，未設定的欄位以內建預設填充；輸出必須是合法 JSON，鍵名穩定。
- FR-067-02：系統必須實作 `claude auto-mode defaults [--label <prefix>]`：輸出內建預設規則 JSON，結構含 environment、allow、soft_deny、hard_deny 四個類別；`--label` 過濾只保留 label 以指定前綴開頭的規則（case-insensitive）。
- FR-067-03：系統必須實作 `claude auto-mode critique [--model <model>]`：將使用者自訂的 auto mode 規則送交模型評估，回傳改進建議；未指定 `--model` 時使用預設模型。
- FR-067-04：系統必須實作 `claude auto-mode reset [-y|--yes]`：移除使用者設定檔（user settings）中的 autoMode 區段並保留其他設定不變；未給 `-y` 時必須先互動確認；`-y` 直接執行。
- FR-067-05：`reset` 在使用者設定檔不含 autoMode 區段時必須為無害 no-op（輸出明確訊息，退出碼 0）。
- FR-067-06：reset 後 `config` 輸出的每個欄位都必須等於 `defaults` 輸出的對應內容。

# 非功能需求 (NFR)
- NFR-067-01：`config`、`defaults`、`reset`（含 -y）不得發起網路請求；僅 `critique` 可呼叫模型 API。
- NFR-067-02：`reset` 修改設定檔時必須原子寫入（先寫暫存檔再 rename），失敗時不得損毀既有設定。
- NFR-067-03：`config`／`defaults` 的 JSON 輸出必須可供管線處理（`| jq`），不得混入非 JSON 的日誌行。

# 驗收條件（可測試）
- AC-067-01：使用者未設定任何 autoMode 時，`ommd auto-mode config` 輸出的 JSON 與 `ommd auto-mode defaults` 輸出的規則等價。
- AC-067-02：於使用者設定檔加入自訂 allow 規則後，`ommd auto-mode config` 中該規則的值為自訂值，其餘欄位仍為預設；執行 `ommd auto-mode reset -y` 後，`ommd auto-mode config` 完全等同 `ommd auto-mode defaults`。
- AC-067-03：`ommd auto-mode defaults --label "bash"` 僅輸出 label 以 `bash` 開頭（不分大小寫）的規則；不含該前綴的規則不出現於輸出。
- AC-067-04：`ommd auto-mode reset`（無 -y）在非互動環境下必須拒絕執行並提示需要確認，不得靜默刪除設定。
- AC-067-05：使用者設定檔無 autoMode 區段時執行 `ommd auto-mode reset -y`，退出碼為 0 且設定檔內容不變。

# 相依
- REQ-002-permission-mode（auto mode 隸屬權限模式；本 REQ 定義其設定的檢視/重置介面）。
- REQ-011-config-layers（使用者/專案/本地三層設定檔的定位與合併順序）。
- 模型呼叫介面（critique 子命令，見 REQ-005/各 provider REQ）。

# 建議里程碑
M2 — 與 permission mode 同里程碑；自動模式的可觀測性（可檢視、可重置）是啟用 auto mode 的前提。

# 開放問題
- auto mode 規則的 JSON schema（environment/allow/soft_deny/hard_deny 各自的欄位定義）目前由 Claude Code 決定；ommd 是否照抄 schema 或另行定義？
- `critique` 的提示詞與評分標準是否需要公開成文件？
- 專案層級（.claude/settings.json）的 autoMode 是否也需要對應的子命令管理，或僅操作 user settings？
