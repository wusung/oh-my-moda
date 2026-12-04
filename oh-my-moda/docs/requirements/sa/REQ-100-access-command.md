# 功能說明
`/access` 管理 Claude Code 存取資源的權限，例如檔案、目錄或服務的存取控制。

# Claude Code 行為（來源）
基於官方文件 commands（2026-12 擷取，原文摘錄）：
- `/access [subcommand] [args]`：Manage access permissions for resources. Subcommands may include `grant`, `revoke`, `list`, etc. (exact behaviour depends on the resource type).

# 使用者故事
作為開發者，我想要透過 `/access` 指令來授予或撤銷對特定檔案或服務的存取權限，以確保只有授權的代理或工具可以存取敏感資源。

# 功能需求 (FR)
- FR-100-01：系統必須實作 `/access grant <resource> <permission>`：授予指定資源的指定權限。
- FR-100-02：系統必須實作 `/access revoke <resource> <permission>`：撤銷指定資源的指定權限。
- FR-100-03：系統必須實作 `/access list [resource]`：列出目前的存取權限設定，若指定資源則僅顯示該資源的權限。
- FR-100-04：`/access` 必須在 Claude 回應進行中佇列執行（與其他指令相同的 queue 語義：Claude 回應完畢後執行）。

# 非功能需求 (NFR)
- NFR-100-01：存取權限變更必須持久化（例如寫入設定檔或專用資料庫），以便後續 session 仍能生效。
- NFR-100-02：權限檢查必須在每次資源存取時進行，未授權的存取必須被拒並回傳明確錯誤訊息。

# 驗收條件（可測試）
- AC-100-01：`/access grant file:/etc/passwd read` 後，後續嘗試讀取該檔案的操作應成功；`/access grant file:/etc/passwd write` 後，寫入操作應成功。
- AC-100-02：`/access revoke file:/etc/passwd write` 後，對該檔案的寫入操作應被拒絕並顯示錯誤訊息。
- AC-100-03：`/access list` 應顯示目前所有授權的資源與權限；`/access list file:/etc/passwd` 應僅顯示該檔案的權限。
- AC-100-04：在 Claude 回應進行中輸入 `/access grant ...` → 於回合結束後執行，權限變更生效。

# 相依
- REQ-011-config-layers（設定檔層級，用於持久化權限設定）
- REQ-003-slash-commands（指令佇列語義）

# 建議里程碑
M3 — 進階權限管理功能，與安全相關功能同批。

# 開放問題
- 權限的細緻度如何定義（例如是否支援讀取/寫取/執行等基本權限，或更細緻的操作）？
- 是否應該支援群組或角色 기반 的權限管理？
- 權限設定的存放位置與格式（JSON、YAML 还是自訂格式）？