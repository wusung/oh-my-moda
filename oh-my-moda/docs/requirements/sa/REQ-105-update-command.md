# 功能說明
`update\|upgrade`：檢查並安裝最新版；套件管理器安裝則改由套件管理器更新。

# Claude Code 行為（來源）
基於官方文件 commands（2026-12 擷取，原文摘錄）：
- `update\|upgrade`：Check for and install the latest version; if installed via package manager, delegate to the package manager for updates。

# 使用者故事
作為開發者，我想要透過 `update` 或 `upgrade` 指令來檢查並安裝 Claude Code 的最新版本，以便輕鬆取得最新功能和安全修補程式，而不需要手動下載和安裝。

# 功能需求 (FR)
- FR-105-01：系統必須實作 `update` 指令，檢查是否有可用的更新。
- FR-105-02：系統必須實作 `upgrade` 指令，安裝最新版本的 Claude Code。
- FR-105-03：當透過套件管理器安裝時，`update\|upgrade` 指令必須將更新過程委派給相應的套件管理器。
- FR-105-04：`update\|upgrade` 必須在 Claude 回應進行中佇列執行（與其他指令相同的 queue 語義：Claude 回應完畢後執行）。

# 非功能需求 (NFR)
- NFR-105-01：更新過程必須顯示進度資訊，以便用戶了解更新狀態。
- NFR-105-02：更新失敗時必須提供明確的錯誤訊息，以便故障排除。
- NFR-105-03：更新程式不應修改或刪除使用者的自訂設定和資料，除非明確獲得使用者同意。

# 驗收條件（可測試）
- AC-105-01：執行 `claude update` 時，若有可用更新，系統應成功下載並安裝最新版本。
- AC-105-02：執行 `claude upgrade` 時，系統應成功安裝最新版本的 Claude Code。
- AC-105-03：在 Claude 回應進行中輸入 `update` 或 `upgrade` → 於回合結束後執行，更新過程開始。
- AC-105-04：當透過套件管理器安裝時，執行 `claude update` 應委派給套件管理器進行更新處理。

# 相依
- REQ-011-config-layers（設定檔層級，用於儲存安裝後的設定）
- REQ-065-doctor-command（診斷工具，用於檢查更新前後的系統狀態）

# 建議里程碑
M3 - 這是一個實用功能，建議在核心功能穩定後實作

# 開放問題
- 是否應該支援更新到特定的預發布版本（beta、rc 等）？
- 更新過程是否應該自動備份現有的設定和資料？
- 是否應該提供回滾指令來復舊到之前的版本？
- 是否應該支援靜默更新模式（無提示或進度顯示）？