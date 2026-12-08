# 功能描述
forward-subagent 子命令：Forward a prompt to a subagent【來源: ommd --help forward-subagent】

# Claude Code 行為（含來源）
基於 `ommd --help forward-subagent` 顯示，forward-subagent 子命令用於將提示詞轉發給子代理。

# 使用者故事
作為一個需要將任務委託給子代理的開發者，我希望能使用 forward-subagent 子命令將提示詞傳遞給特定的子代理，這樣我就可以在不離開當前工作流程的情況下，讓子代理執行特定任務並返回結果。

# 功能需求 (FR)
FR-218-01: 系統必須實作 forward-subagent 子命令。
FR-218-02: forward-subagent 子命令必須接受子代理識別作為參數。
FR-218-03: forward-subagent 子命令必須允許使用者提供要轉發的提示詞作為後續參數。
FR-218-04: forward-subagent 子命令必須將提示詞轉發至指定的子代理。
FR-218-05: forward-subagent 子命令必須在互動模式下等待子代理回應並將回應顯示給使用者（除非使用非互動模式）。

# 非功能需求
NFR-218-01: forward-subagent 子命令應該在合理時間內回應。
NFR-218-02: forward-subagent 子命令應該適當處理錯誤情況（例如，子代理不存在）並提供有意義的錯誤訊息。
NFR-218-03: forward-subagent 子命令應該支援與既有子代理系統的整合。
NFR-218-04: forward-subagent 子命令應該遵守既有的權限模式（若適用）。

# 驗收條件（可測試）
AC-218-01: 給定一個有效的子代理識別和一個測試提示詞，使用 forward-subagent 子命令應該能夠將提示詞轉發至該子代理並返回子代理的回應。
AC-218-02: 給定一個無效的子代理識別，使用 forward-subagent 子命令應該返回明確的錯誤訊息。
AC-218-03: forward-subagent 子命令應該支援透過子代理名稱或標籤指定子代理。
AC-218-04: forward-subagent 子命令應該在非互動模式下（如使用 -p 旗標）返回結構化結果（JSON 或純文字，依據 --output-format 設定）。

# 相依
- 子代理管理系統（必須能夠解析子代理識別對應的實際子代理實例）
- 提示詞傳遞機制（必須能夠將使用者提供的提示詞傳遞至目標子代理）
- 回應捕捉機制（必須能夠接收並返回子代理的回應）

# 建議里程碑
M2 - 這是一個增強功能，應該在核心功能完成後實作。

# 開放問題
- forward-subagent 子命令應該如何處理子代理的長時間執行任務？
- 是否應該提供選項來指定等待子代理回應的超時時間？
- forward-subagent 子命令應該如何與 existing agent-prompt 系統互動？