> **已併入 REQ-024（PM 2026-12-20，backlog 57bb45803，REQ-024 OQ-2）。** `--no-chrome` 在 API key 登入下與 `--chrome` 一樣不生效，沒有可獨立驗收的行為。backlog SA-058 在 v0.8.0 promote 後改為 Superseded by SA-024。以下保留原文作為紀錄，不再維護。

# 功能描述
--no-chrome 選項用於關閉 Claude Code 在 Chrome 模式下的運行，即不在 Chrome 瀏覽器中打開介面。

# Claude Code 行為（含來源）
當指定 `--no-chrome` 時，Claude Code 不會嘗試在 Chrome 瀏覽器中打開介面，而是保持在終端機模式或使用其他指定的介面。這是 `--chrome` 選項的反選項。【來源: claude --help】{: .claude-help}

# 使用者故事
作為一個 prefer 使用終端機或特定 IDE 環境的開發者，我不希望 Claude Code 自動在 Chrome 中打開，這樣我就可以完全控制我的工作環境，避免不必要的視窗彈出或環境切換。

# 功能需求 (FR)
FR-058-01: 系統必須接受 `--no-chrome` 選項作為啟動參數
FR-058-02: 當同時指定 `--chrome` 和 `--no-chrome` 時，系統必須有明確的優先級規則（建議 --no-chrome 優先）
FR-058-03: 當指定 `--no-chrome` 時，系統必須不嘗試啟動或連接到 Chrome 瀏覽器介面

# 非功能需求
NFR-058-01: 此選項不應該增加啟動時間
NFR-058-02: 功能應該與 --chrome 選項正確互動
NFR-058-03: 在未指定此選項時，系統應該保持原有的 Chrome 整合行為

# 驗收條件（可測試）
AC-058-01: 執行 `claude --no-chrome --print "test"` 時，系統不應該嘗試啟動 Chrome 瀏覽器
AC-058-02: 執行 `claude --chrome --no-chrome --print "test"` 時，系統應該遵循優先級規則（建議以 --no-chrome 為準）
AC-058-03: 在一般使用中（未指定 --chrome），添加 --no-chrome 不應該改變系統行為

# 相依
- 介面啟動系統（必須能夠根據選項決定是否啟動 Chrome 介面）
- Chrome 整合系統（如果實作的話）

# 建議里程碑
M2 - 這是一個介面選項特性，建議在基礎功能穩定後添加

# 開放問題
- --no-chrome 和 --no-chrome 是否應該有相同的效果？（--no-chrome 似乎是標準形式）
- 是否應該提供更細粒度的介面控制選項？