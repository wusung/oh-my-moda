# 功能說明
`/terminal-setup` 設定終端機的行為與外觀，例如提示字元、顏色、字型等；可透過互動介面調整設定，或直接傳入參數套用預設配置。

# Claude Code 行為（來源）
基於官方文件 commands（2026-12 擷取，原文摘錄）：
- `/terminal-setup`：Configure terminal settings such as prompt, colors, and font via an interactive interface or direct parameters.{: .doc}
- 可在回應進行中佇列執行（與其他指令相同的 queue 語義：Claude 回應完畢後執行）。{: .doc}

# 使用者故事
作為終端機重度使用者，我想自訂 Claude Code 的終端機外觀與行為，以匹配我的工作流程與偏好，而不需要手動編輯設定檔或使用外部工具；作為團隊成員，我想將終端機設定標準化，以確保在不同環境下有一致的體驗。

# 功能需求 (FR)
- FR-099-01：系統必須實作 `/terminal-setup`：開啟互動式終端機設定介面，允許使用者調整提示字元、顏色方案、字型大小等選項。
- FR-099-02：使用者可透過參數直接套用預設配置（如 `/terminal-setup default`、`/terminal-setup minimal`）。
- FR-099-03：設定必須持久化儲存，並在後續會話中自動套用。
- FR-099-04：`/terminal-setup` 必須在 Claude 回應進行中立即執行（不排隊至回合結束）。
- FR-099-05：設定變更應立即生效，無需重新啟動 Claude Code。

# 非功能需求 (NFR)
- NFR-099-01：互動設定介面不得中斷進行中的回合；關閉後 UI 完全恢復。
- NFR-099-02：設定值必須驗證以防止無效輸入導致終端機異常行為。
- NFR-099-03：預設配置應適用於常見的終端機 emulator（如 iTerm2、GNOME Terminal、Windows Terminal）。

# 驗收條件（可測試）
- AC-099-01：`/terminal-setup` → 顯示互動終端機設定介面，列出可調整的設定項目與當前值。
- AC-099-02：`/terminal-setup default` → 套用預設配置並更新設定檔；設定變更後終端機提示字元、顏色等應反映預設值。
- AC-099-03：完成互動設定後 → 設定持久化儲存，下次啟動 Claude Code 時自動套用。
- AC-099-04：Claude 回應進行中輸入 `/terminal-setup` → 於回合結束後執行，開啟設定介面。

# 相依
- REQ-011-config-layers（設定檔層級：使用者/專案/本地設定）
- REQ-003-slash-commands（指令解析）
- REQ-078-keybindings（若設定涉及鍵盤快捷鍵）

# 建議里程碑
M3 — 終端機自訂功能，與其他介面設定指令同批。

# 開放問題
- 預設配置的名稱與細節（如 default、minimal、classic）需導入決策。
- 是否應允許使用者匯入/匯出終端機設定以共享或備份？需導入決策。
- 設定介面應支援哪些終端機 emulator 特有的功能（如圖形支援、連結點擊）？需設計。