# 功能描述
ommd instance 子命令用於管理 Herdr agent 實例，包括列出、啟動、停止、重啟及查看日誌等操作。此功能使得使用者能透過 ommd CLI 直接控制 Herdr 中的 agent 實例，無需進入 Herdr 互動介面。

# Claude Code 行為（含來源）
ommd 提示 `ommd instance` 子命令及其子命令（list, start, stop, restart, logs, help），來源為 `ommd --help` 和 `ommd instance --help`。
【來源: ommd --help】{: .claude-help}
【來源: ommd instance --help】{: .claude-help}

# 使用者故事
作為一個需要監控和控制 Herdr agent 實例的開發者或系統管理員，我希望能透過簡單的 ommd 指令列出所有 agent 實例、啟動特定實例、停止運行中的實例、重啟以更新配置，以及查看實例的日誌以便除錯。這樣我就能快速響應異常狀態並保持系統穩定運行。

# 功能需求 (FR)
FR-215-01: 系統必須提供 `ommd instance list` 子命令，列出所有目前的 Herdr agent 實例，顯示實例名稱、狀態及相關資訊。
FR-215-02: 系統必須提供 `ommd instance start <name>` 子命令，啟動指定名稱的 agent 實例。
FR-215-03: 系統必須提供 `ommd instance stop <name>` 子命令，停止指定名稱的 agent 實例。
FR-215-04: 系統必須提供 `ommd instance restart <name>` 子命令，重啟指定名稱的 agent 實等。
FR-215-05: 系統必須提供 `ommd instance logs <name>` 子命令，顯示指定 agent 實例的最近日誌。
FR-215-06: 所有子命令必須支援 `-h, --help` 選項顯示使用說明。
FR-215-07: 系統必須在執行失敗時返回適當的離開代碼及錯誤訊息。

# 非功能需求
NFR-215-01: 子命令執行時應該在合理的時間內完成（例如，列出實例應在數秒內）。
NFR-215-02: 系統應該適當處理不存在的實例名稱，返回明確的錯誤訊息。
NFR-215-03: 實例狀態變更應該是原子操作，避免競爭條件。
NFR-215-04: 日誌輸出應該能夠限制行數或提供分頁功能（可選）。
NFR-215-05: 變更應該符合 Herdr 的實例管理機制，不應繞過 Herdr 的安全限制。

# 驗收條件（可測試）
AC-215-01: 執行 `ommd instance list` 時，應該返回一個表格或清單，包含目前所有 Herdr agent 實例的名稱與狀態（例如，running, stopped）。
AC-215-02: 執行 `ommd instance start test-instance` 後，該實例應該變為 running 狀態，且可透過 `ommd instance list` 觀察到。
AC-215-03: 執行 `ommd instance stop test-instance` 後，該實例應該變為 stopped 狀態。
AC-215-04: 執�行 `ommd instance restart test-instance` 後，實例應該先停止再啟動，最終處於 running 狀態。
AC-215-05: 執行 `ommd instance logs test-instance` 應該返回該實例的最近日誌內容（若無日誌則提示無日誌）。
AC-215-06: 執行 `ommd instance --help` 或任何子命令的 `-h` 選項應該顯示正確的使用說明。
AC-215-07: 對於不存在的實例名稱執行 start/stop/restart/logs 應該返回錯誤訊息且離開代碼非零。

# 相依
- Herdr agent 實例管理介面（必須能夠查詢、啟動、停止、重啟實例）
- ommd CLI 框架（必須能解析子命令與選項）
- 日誌儲存與讀取機制（必須能夠取得實例的日誌輸出）

# 建議里程碑
M2 - 此功能為增強型管理功能，建議在基礎選項實作完成後進行。

# 開放問題
- 是否應該支援一次對多個實例進行操作（例如，`ommd instance stop all`）？
- 日誌輸出應該預設顯示多少行？是否應該提供 `--lines` 選項？
- 是否應該加入 `--follow` 選項來即時追蹤日誌（類似 tail -f）？

# 變更紀錄
- 2026-12-06：初始版本，參考 ommd instance 子命令撰寫。