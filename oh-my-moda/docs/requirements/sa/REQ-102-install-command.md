# 功能說明
`install [options] [target]` 安裝 Claude Code 原生建置。使用 [target] 選擇版本（穩定、最新或特定版本號）。

# Claude Code 行為（來源）
基於 `claude --help` 與官方文件 cli-reference（2026-12-22 重新查證；互動指令文件 commands 沒有 `/install`）：
- `install [options] [target]`：Install the Claude Code native build. Use [target] to pick a version (stable, latest, or a version number)。

# 使用者故事
作為開發者，我想要透過 `install` 指令來安裝或更新 Claude Code 的原生建置，以便輕鬆取得最新功能和安全修補程式，而不需要手動下載和安裝。

# 功能需求 (FR)
- FR-102-01：系統必須實作 `install` 指令，接受目標版本參數（如 stable、latest 或特定版本號）。
- FR-102-02：`install` 指令必須能夠下載並安裝指定版本的 Claude Code 原生建置。
- FR-102-03：**作廢（2026-12-22，PM 裁決）**。原文：在 Claude 回應進行中佇列執行。理由：CC 的 `install` 只有終端機子命令，沒有互動的 `/install`，不存在佇列情境。

# 非功能需求 (NFR)
- NFR-102-01：安裝過程必須顯示進度資訊，以便用戶了解安裝狀態。
- NFR-102-02：安裝失敗時必須提供明確的錯誤訊息，以便故障排除。

# 驗收條件（可測試）
- AC-102-01：`install latest` 應成功下載並安裝最新版本的 Claude Code。
- AC-102-02：`install stable` 應成功下載並安裝穩定版本的 Claude Code。
- AC-102-03：`install 1.2.3` 應成功下載並安裝版本 1.2.3 的 Claude Code。
- AC-102-04：**作廢（2026-12-22，PM 裁決）**。隨 FR-102-03 作廢，不再驗收。

# 相依
- REQ-011-config-layers（設定檔層級，用於儲存安裝後的設定）

# 建議里程碑
M1 — 基礎安裝功能，與其他基本指令同批。

# 開放問題
- 是否應該支援從自訂 URL 安裝 Claude Code 建置？
- 安裝過程是否應該自動備份現有的設定和資料？
- 是否應該提供卸載指令來移除已安裝的 Claude Code 建置？

# 變更紀錄
- 初版（SA-102）。
- 2026-12-22（SA；PM 裁決）：FR-102-03、AC-102-04 作廢，保留編號；更正來源；移除對 REQ-003 的相依。
